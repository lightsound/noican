//! See docs/adr/0003-coreaudio-transport.md#worker-pump.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use noican_core::{DriftServo, InputResampler, SwitchingEngine};
use rtrb::{Consumer, Producer};

use crate::WORKER_BLOCK_SAMPLES;
use crate::monitor::MonitorTee;
use crate::observe::{StreamLevels, WorkerBlockStats};

pub(crate) const NATIVE_CHUNK_SAMPLES: usize = 480;

pub(crate) const OUTPUT_STALL_BLOCKS: usize = 300;

pub(crate) const WORKER_JOIN_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(500);

pub(crate) fn join_within(
    worker: std::thread::JoinHandle<()>,
    timeout: std::time::Duration,
) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    while !worker.is_finished() {
        if std::time::Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let _ignored = worker.join();
    true
}

pub(crate) struct PumpLinks {
    pub(crate) engine: SwitchingEngine,
    pub(crate) input: Consumer<f32>,
    pub(crate) output: Producer<f32>,
    pub(crate) tee: MonitorTee,
    pub(crate) levels: Arc<StreamLevels>,
    pub(crate) detached: Arc<AtomicBool>,
    pub(crate) faulted: Arc<AtomicBool>,
    pub(crate) block_stats: Arc<WorkerBlockStats>,
}

pub(crate) struct ClockBridge {
    resampler: InputResampler,
    servo: DriftServo,
    output_pulses: Arc<AtomicU64>,
    converted: Vec<f32>,
    last_output_pulses: u64,
    output_idle_blocks: usize,
}

impl ClockBridge {
    pub(crate) fn new(
        resampler: InputResampler,
        servo: DriftServo,
        output_pulses: Arc<AtomicU64>,
    ) -> Self {
        let converted = Vec::with_capacity(resampler.max_output_len(NATIVE_CHUNK_SAMPLES));
        Self {
            resampler,
            servo,
            output_pulses,
            converted,
            last_output_pulses: 0,
            output_idle_blocks: 0,
        }
    }

    fn follow(&mut self, links: &PumpLinks, pending: usize) {
        let buffered = (links.output.buffer().capacity() - links.output.slots())
            + pending
            + self.resampler.to_engine_samples(links.input.slots());
        self.resampler.set_drift_ppm(self.servo.update(buffered));
        let pulses = self.output_pulses.load(Ordering::Relaxed);
        if pulses == self.last_output_pulses {
            self.output_idle_blocks = self.output_idle_blocks.saturating_add(1);
            if self.output_idle_blocks >= OUTPUT_STALL_BLOCKS {
                links.faulted.store(true, Ordering::Release);
            }
        } else {
            self.last_output_pulses = pulses;
            self.output_idle_blocks = 0;
        }
    }
}

pub(crate) struct Pump {
    links: PumpLinks,
    bridge: ClockBridge,
    chunk: [f32; NATIVE_CHUNK_SAMPLES],
    pending: VecDeque<f32>,
    input_block: [f32; WORKER_BLOCK_SAMPLES],
    output_block: [f32; WORKER_BLOCK_SAMPLES],
}

impl Pump {
    pub(crate) fn new(links: PumpLinks, bridge: ClockBridge) -> Self {
        let converted = bridge.converted.capacity();
        links.levels.reset();
        links.block_stats.reset();
        Self {
            links,
            bridge,
            chunk: [0.0; NATIVE_CHUNK_SAMPLES],
            pending: VecDeque::with_capacity(converted + WORKER_BLOCK_SAMPLES),
            input_block: [0.0; WORKER_BLOCK_SAMPLES],
            output_block: [0.0; WORKER_BLOCK_SAMPLES],
        }
    }

    pub(crate) fn step(&mut self) -> bool {
        let mut popped = 0;
        while popped < NATIVE_CHUNK_SAMPLES {
            let Ok(sample) = self.links.input.pop() else {
                break;
            };
            self.chunk[popped] = sample;
            popped += 1;
        }
        if popped == 0 {
            return false;
        }
        let bridge = &mut self.bridge;
        bridge.converted.clear();
        bridge
            .resampler
            .process(&self.chunk[..popped], &mut bridge.converted);
        self.pending.extend(bridge.converted.iter().copied());
        while self.pending.len() >= WORKER_BLOCK_SAMPLES {
            for slot in &mut self.input_block {
                *slot = self.pending.pop_front().unwrap_or(0.0);
            }
            self.run_block();
            self.bridge.follow(&self.links, self.pending.len());
        }
        true
    }

    fn run_block(&mut self) {
        let started = std::time::Instant::now();
        let links = &mut self.links;
        if links
            .engine
            .process_block(&self.input_block, &mut self.output_block)
            .is_err()
        {
            self.output_block.fill(0.0);
            links.faulted.store(true, Ordering::Release);
        }
        if !links.detached.load(Ordering::Acquire) {
            links.levels.update(&self.input_block, &self.output_block);
            let _teed = links.tee.feed(&self.output_block);
        }
        for sample in self.output_block.iter().copied() {
            let _ignored = links.output.push(sample);
        }
        links
            .block_stats
            .record(u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX));
    }
}

impl Drop for Pump {
    fn drop(&mut self) {
        if !self.links.detached.load(Ordering::Acquire) {
            self.links.levels.reset();
        }
        self.links.block_stats.reset();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicI32;

    use noican_core::{IntensityControl, Passthrough, Stage, StageError};
    use rtrb::RingBuffer;

    use super::*;
    use crate::callback::{CaptureFeed, OutputFeed, StarvationWatch};
    use crate::monitor::MonitorState;

    const RING_CAPACITY: usize = 48_000;
    const PRIME_SAMPLES: usize = 2_400;
    const CALLBACK_FRAMES: usize = 512;
    const TICKS_PER_SECOND: usize = 94;

    struct Failing;

    impl Stage for Failing {
        fn id(&self) -> &'static str {
            "failing"
        }

        fn process_block(&mut self, _input: &[f32], _output: &mut [f32]) -> Result<(), StageError> {
            Err(StageError::Inference("simulated".to_owned()))
        }

        fn latency_samples(&self) -> usize {
            0
        }

        fn reset(&mut self) {}
    }

    struct Rig {
        pump: Pump,
        capture: CaptureFeed,
        render: OutputFeed,
        pulses: Arc<AtomicU64>,
        captured: Arc<AtomicU64>,
        faulted: Arc<AtomicBool>,
        overruns: Arc<AtomicU64>,
        underruns: Arc<AtomicU64>,
        block_stats: Arc<WorkerBlockStats>,
        levels: Arc<StreamLevels>,
        detached: Arc<AtomicBool>,
        next: u32,
        owed: u64,
        rendered: Vec<f32>,
    }

    impl Rig {
        fn new(stage: Box<dyn Stage>, capture_rate: u32) -> Self {
            Self::with_cushion(stage, capture_rate, PRIME_SAMPLES)
        }

        fn with_cushion(stage: Box<dyn Stage>, capture_rate: u32, cushion: usize) -> Self {
            let (input_producer, input) = RingBuffer::new(RING_CAPACITY);
            let (mut output, output_consumer) = RingBuffer::new(RING_CAPACITY);
            let (monitor_producer, _monitor_consumer) = RingBuffer::new(RING_CAPACITY);
            let (_publisher, engine) = SwitchingEngine::new(
                stage,
                240,
                WORKER_BLOCK_SAMPLES,
                IntensityControl::default(),
            )
            .expect("engine");
            let faulted = Arc::new(AtomicBool::new(false));
            let overruns = Arc::new(AtomicU64::new(0));
            let underruns = Arc::new(AtomicU64::new(0));
            let block_stats = Arc::new(WorkerBlockStats::new());
            let pulses = Arc::new(AtomicU64::new(0));
            let captured = Arc::new(AtomicU64::new(0));
            let levels = Arc::new(StreamLevels::new());
            let detached = Arc::new(AtomicBool::new(false));
            for _ in 0..cushion {
                output.push(0.0).expect("room to prime");
            }
            let bridge = ClockBridge::new(
                InputResampler::new(capture_rate, NATIVE_CHUNK_SAMPLES).expect("resampler"),
                DriftServo::new(cushion),
                Arc::clone(&pulses),
            );
            let links = PumpLinks {
                engine,
                input,
                output,
                tee: MonitorTee::new(
                    monitor_producer,
                    Arc::new(AtomicI32::new(MonitorState::Off.as_raw())),
                ),
                levels: Arc::clone(&levels),
                detached: Arc::clone(&detached),
                faulted: Arc::clone(&faulted),
                block_stats: Arc::clone(&block_stats),
            };
            Self {
                pump: Pump::new(links, bridge),
                capture: CaptureFeed::new(input_producer, Arc::clone(&overruns)),
                render: OutputFeed::primed_ring(
                    output_consumer,
                    Arc::clone(&underruns),
                    StarvationWatch::new(capture_rate, Arc::clone(&captured), Arc::clone(&faulted)),
                ),
                pulses,
                captured,
                faulted,
                overruns,
                underruns,
                block_stats,
                levels,
                detached,
                next: 0,
                owed: 0,
                rendered: Vec::new(),
            }
        }

        fn capture(&mut self, frames: usize) {
            let mut block = Vec::with_capacity(frames);
            for _ in 0..frames {
                self.next += 1;
                block.push(signal(self.next));
            }
            self.capture.push(&block);
            self.captured
                .fetch_add(u64::try_from(frames).expect("small"), Ordering::Relaxed);
        }

        fn work(&mut self) {
            while self.pump.step() {}
        }

        fn render(&mut self, frames: usize) {
            let start = self.rendered.len();
            self.rendered.resize(start + frames, 0.0);
            self.render.render(&mut self.rendered[start..], 1);
            self.pulses.fetch_add(1, Ordering::Relaxed);
        }

        fn own_clock_tick(&mut self, rate: u32, drift_ppm: i32, capturing: bool) {
            self.own_clock_callbacks(rate, drift_ppm, CALLBACK_FRAMES, capturing);
        }

        fn own_clock_callbacks(
            &mut self,
            rate: u32,
            drift_ppm: i32,
            frames: usize,
            capturing: bool,
        ) {
            const PERIOD: u64 = 48_000 * 1_000_000;
            self.owed +=
                u64::from(rate) * u64::from(1_000_000_u32.saturating_add_signed(drift_ppm));
            while self.owed >= PERIOD {
                self.owed -= PERIOD;
                if capturing {
                    self.capture(frames);
                    self.work();
                }
            }
            self.render(frames);
        }

        fn occupancy(&self) -> usize {
            let pump = &self.pump;
            let queued = pump.links.input.slots();
            (pump.links.output.buffer().capacity() - pump.links.output.slots())
                + pump.pending.len()
                + pump.bridge.resampler.to_engine_samples(queued)
        }

        fn audible(&self) -> Vec<f32> {
            self.rendered
                .iter()
                .copied()
                .filter(|sample| sample.to_bits() != 0)
                .collect()
        }

        fn faulted(&self) -> bool {
            self.faulted.load(Ordering::Acquire)
        }

        fn overruns(&self) -> u64 {
            self.overruns.load(Ordering::Relaxed)
        }

        fn underruns(&self) -> u64 {
            self.underruns.load(Ordering::Relaxed)
        }
    }

    #[expect(clippy::cast_precision_loss, reason = "the values stay far below 2^24")]
    fn signal(index: u32) -> f32 {
        ((index % 1_000) + 1) as f32 / 1_000.0
    }

    #[test]
    fn a_capture_reaches_the_output_behind_the_cushion() {
        let mut rig = Rig::new(Box::new(Passthrough), 48_000);
        for _ in 0..200 {
            rig.own_clock_tick(48_000, 0, true);
        }

        let silence = rig.rendered.len() - rig.audible().len();
        assert_eq!(silence, PRIME_SAMPLES, "only the cushion is silent");
        assert_eq!(rig.block_stats.blocks(), 213);
        assert_eq!((rig.overruns(), rig.underruns()), (0, 0));
        assert!(!rig.faulted());

        drop(rig.pump);
        assert_eq!(rig.block_stats.blocks(), 0);
    }

    #[test]
    fn an_own_clock_capture_is_held_near_the_primed_depth_despite_drift() {
        for (rate, drift_ppm) in [(48_000, -300), (44_100, 300)] {
            let mut rig = Rig::new(Box::new(Passthrough), rate);
            let (mut low, mut high) = (usize::MAX, 0);
            for _ in 0..40 * TICKS_PER_SECOND {
                rig.own_clock_tick(rate, drift_ppm, true);
                low = low.min(rig.occupancy());
                high = high.max(rig.occupancy());
            }

            let case = format!("{rate} Hz at {drift_ppm} ppm: {low}..{high}");
            assert!(
                low >= PRIME_SAMPLES - 2 * CALLBACK_FRAMES - WORKER_BLOCK_SAMPLES,
                "{case}"
            );
            assert!(high <= PRIME_SAMPLES + CALLBACK_FRAMES, "{case}");
            assert_eq!((rig.overruns(), rig.underruns()), (0, 0), "{case}");
            assert!(!rig.faulted(), "{case}");
        }
    }

    fn gaps_over_forty_seconds(rate: u32, frames: usize, cushion: usize) -> u64 {
        let mut gaps = 0;
        for drift_ppm in [-300, 300] {
            let mut rig = Rig::with_cushion(Box::new(Passthrough), rate, cushion);
            for _ in 0..40 * 48_000 / frames {
                rig.own_clock_callbacks(rate, drift_ppm, frames, true);
                if rig.underruns() > 0 {
                    break;
                }
            }
            gaps += rig.underruns();
        }
        gaps
    }

    #[test]
    fn a_cushion_half_a_block_under_the_phase_estimate_leaves_gaps() {
        for (rate, frames) in [(48_000, 512), (48_000, 128), (16_000, 512)] {
            let cushion =
                crate::cushion::phase_estimate(rate, frames, frames) - WORKER_BLOCK_SAMPLES / 2;
            let gaps = gaps_over_forty_seconds(rate, frames, cushion);
            assert!(gaps > 0, "{rate} Hz, {frames} frames, cushion {cushion}");
        }
    }

    #[test]
    fn a_48_khz_capture_at_512_frames_gaps_at_30_ms_of_cushion_and_not_at_35() {
        assert!(gaps_over_forty_seconds(48_000, CALLBACK_FRAMES, 1_440) > 0);
        assert_eq!(gaps_over_forty_seconds(48_000, CALLBACK_FRAMES, 1_680), 0);
    }

    #[test]
    fn a_44_1_khz_capture_at_512_frames_is_gap_free_under_the_phase_estimate() {
        let estimate = crate::cushion::phase_estimate(44_100, CALLBACK_FRAMES, CALLBACK_FRAMES);
        assert!(estimate > 1_440, "{estimate}");
        assert_eq!(gaps_over_forty_seconds(44_100, CALLBACK_FRAMES, 1_440), 0);
    }

    #[test]
    fn a_capture_dropout_underruns_then_recovers_without_a_fault() {
        let mut rig = Rig::new(Box::new(Passthrough), 48_000);
        let dropout = 5 * TICKS_PER_SECOND..5 * TICKS_PER_SECOND + 28;
        let mut after_dropout = 0;
        let mut shallowest = usize::MAX;
        for tick in 0..40 * TICKS_PER_SECOND {
            rig.own_clock_tick(48_000, 100, !dropout.contains(&tick));
            if tick == dropout.end {
                after_dropout = rig.underruns();
            }
            if tick >= dropout.end {
                shallowest = shallowest.min(rig.occupancy());
            }
        }

        assert!(after_dropout > 20, "{after_dropout}");
        assert_eq!(rig.underruns(), after_dropout);
        assert!(shallowest < CALLBACK_FRAMES, "{shallowest}");
        assert!(
            rig.occupancy() > PRIME_SAMPLES - 2 * CALLBACK_FRAMES,
            "{}",
            rig.occupancy()
        );
        assert!(!rig.faulted());
    }

    #[test]
    fn a_silent_output_device_faults_the_pump() {
        let mut own = Rig::new(Box::new(Passthrough), 48_000);
        for _ in 0..OUTPUT_STALL_BLOCKS - 10 {
            own.capture(NATIVE_CHUNK_SAMPLES);
            own.work();
        }
        assert!(!own.faulted());

        own.render(CALLBACK_FRAMES);
        for _ in 0..OUTPUT_STALL_BLOCKS - 10 {
            own.capture(NATIVE_CHUNK_SAMPLES);
            own.work();
        }
        assert!(!own.faulted());

        for _ in 0..20 {
            own.capture(NATIVE_CHUNK_SAMPLES);
            own.work();
        }
        assert!(own.faulted());
    }

    #[test]
    fn a_worker_that_stops_draining_faults_after_a_second_of_silence() {
        let mut rig = Rig::new(Box::new(Passthrough), 48_000);
        for _ in 0..2 * TICKS_PER_SECOND {
            rig.own_clock_tick(48_000, 0, true);
        }
        assert!(!rig.faulted());

        let mut silent_ticks = 0;
        while !rig.faulted() {
            rig.capture(CALLBACK_FRAMES);
            rig.render(CALLBACK_FRAMES);
            silent_ticks += 1;
            assert!(silent_ticks < 2 * TICKS_PER_SECOND, "never faulted");
        }
        assert!(silent_ticks > TICKS_PER_SECOND, "{silent_ticks}");
    }

    #[test]
    fn a_long_capture_dropout_is_left_to_the_input_heartbeat() {
        let mut rig = Rig::new(Box::new(Passthrough), 48_000);
        for tick in 0..20 * TICKS_PER_SECOND {
            let capturing = !(2 * TICKS_PER_SECOND..12 * TICKS_PER_SECOND).contains(&tick);
            rig.own_clock_tick(48_000, 0, capturing);
        }
        assert!(rig.underruns() > 9 * 94, "{}", rig.underruns());
        assert!(!rig.faulted());
    }

    #[test]
    fn a_stage_that_outputs_silence_is_not_starvation() {
        struct Mute;

        impl Stage for Mute {
            fn id(&self) -> &'static str {
                "mute"
            }

            fn process_block(
                &mut self,
                _input: &[f32],
                output: &mut [f32],
            ) -> Result<(), StageError> {
                output.fill(0.0);
                Ok(())
            }

            fn latency_samples(&self) -> usize {
                0
            }

            fn reset(&mut self) {}
        }

        let mut rig = Rig::new(Box::new(Mute), 48_000);
        for _ in 0..10 * TICKS_PER_SECOND {
            rig.own_clock_tick(48_000, 0, true);
        }
        assert_eq!(rig.underruns(), 0);
        assert!(!rig.faulted());
    }

    #[test]
    fn a_finished_worker_is_joined_and_a_hung_one_is_let_go() {
        let quick = std::thread::spawn(|| {});
        assert!(join_within(quick, WORKER_JOIN_TIMEOUT));

        let (release, blocked) = std::sync::mpsc::channel::<()>();
        let hung = std::thread::spawn(move || {
            let _released = blocked.recv();
        });
        let started = std::time::Instant::now();
        assert!(!join_within(hung, std::time::Duration::from_millis(50)));
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        drop(release);
    }

    #[test]
    fn a_detached_pump_leaves_the_shared_meters_to_its_successor() {
        let mut rig = Rig::new(Box::new(Passthrough), 48_000);
        rig.levels.update(&[0.0; 480], &[0.0; 480]);
        rig.detached.store(true, Ordering::Release);
        rig.capture(CALLBACK_FRAMES);
        rig.work();
        assert!(rig.levels.input().abs() < f32::EPSILON, "no meter write");
        rig.levels.update(&[0.5], &[0.5]);
        let levels = Arc::clone(&rig.levels);
        drop(rig);
        assert!(
            (levels.input() - 0.5).abs() < f32::EPSILON,
            "no reset on drop"
        );
    }

    #[test]
    fn a_failing_stage_renders_silence_and_faults() {
        let mut rig = Rig::new(Box::new(Failing), 48_000);
        rig.capture(CALLBACK_FRAMES);
        rig.work();
        rig.render(WORKER_BLOCK_SAMPLES);

        assert!(rig.faulted());
        assert!(rig.rendered.iter().all(|sample| sample.to_bits() == 0));
        assert_eq!(rig.block_stats.blocks(), 1);
    }
}
