use super::*;
use metrics::{Route, median, parse, probe};

const SIZE: (u32, u32) = (7680, 4320);
const START: &str = "zero_copy_requested=false surface=d3d11 surface_path=native texture=p010 extra_frames=auto restart_ms=450 width=7680 height=4320 hwdec=d3d11va\n";

fn sample(times: [f64; 3]) -> String {
    let mut s = START.to_owned();
    for (target, t) in [1.4, 0.4, 1.2].into_iter().zip(times) {
        s += &format!(
            "target_s={target} landed_s={target} error_ms=0 seek_ms={t} decoder=d3d11va seek_surface=d3d11 seek_surface_path=native seek_texture=p010\n"
        );
    }
    s
}
fn seek(s: &str) -> Result<metrics::Measurement> {
    parse(s, false, false, false, SIZE)
}

#[test]
fn headless_probe_is_only_for_dimensions() {
    assert_eq!(
        probe("library_ready_ms=3\nhwdec=no video=7680x4320 audio=aac"),
        Ok(SIZE)
    );
    for s in ["video=0x0", "video=123", "notvideo=12x12", "video=4x"] {
        assert!(probe(s).is_err())
    }
}
#[test]
fn mirror_the_second_round() {
    let ids = [0, 1, 2, 3, 4, 5];
    assert_eq!(order(&ids, 2), vec![5, 4, 3, 2, 1, 0]);
    assert_eq!(order(&ids, 3), ids);
    assert_eq!(order(&[0, 4], 2), vec![4, 0]);
}
#[test]
fn aggregate_process_medians_not_flattened_samples() {
    let all = [[1., 2., 3.], [4., 5., 6.], [1., 7., 8.]];
    let v = all.map(|a| seek(&sample(a)).unwrap().seek_ms().unwrap());
    assert_eq!(median(&v), Some(5.));
    assert_eq!(median(&[4., 1., 2., 3.]), Some(2.5));
    assert_eq!(median(&[]), None);
}
#[test]
fn path_needs_all_four_samples() {
    let s = sample([3., 2., 1.]);
    assert_eq!(seek(&s).unwrap().route, Route::Native);
    let fallback = s.replacen(
        "decoder=d3d11va seek_surface=d3d11 seek_surface_path=native",
        "decoder=no seek_surface=other seek_surface_path=software",
        1,
    );
    assert_eq!(seek(&fallback).unwrap().route, Route::Changed);
    let software = s
        .replace("d3d11va", "no")
        .replace("=d3d11", "=other")
        .replace("native", "software");
    assert_eq!(seek(&software).unwrap().route, Route::Software);
    let copy = s
        .replace("d3d11va", "d3d11va-copy")
        .replace("surface=d3d11", "surface=other")
        .replace("native", "copy-back");
    assert_eq!(seek(&copy).unwrap().route, Route::CopyBack);
}
#[test]
fn mapper_request_is_not_proof() {
    let s = sample([3., 2., 1.])
        .replace("false", "true")
        .replace("native", "direct-request");
    assert!(seek(&s).is_err());
    assert!(parse(&s, false, true, true, SIZE).is_err());
    let s = s.replace("extra_frames=auto", "extra_frames=5");
    assert_eq!(
        parse(&s, false, true, true, SIZE).unwrap().route,
        Route::DirectRequest
    );
    let s = s
        .replace("surface=d3d11", "surface=other")
        .replace("direct-request", "converted");
    assert_eq!(
        parse(&s, false, true, true, SIZE).unwrap().route,
        Route::Converted
    );
}
#[test]
fn reject_invalid_or_incomplete_data() {
    let s = sample([3., 2., 1.]);
    for bad in ["NaN", "-1", "inf", "?"] {
        assert!(seek(&s.replace("seek_ms=3", &format!("seek_ms={bad}"))).is_err())
    }
    assert!(seek(START).is_err());
    assert!(seek(&s.replace("target_s=1.2", "target_s=1.0")).is_err());
    assert!(seek(&(s.clone() + &s)).is_err());
    let late = s.replace("landed_s=1.2 error_ms=0", "landed_s=1.1 error_ms=100");
    assert_eq!(seek(&late).unwrap().status(), "error-over-40ms");
}
#[test]
fn playback_tracks_drops_and_fallback() {
    let s = format!(
        "{START}play_cpu_pct=0.11 surface_end=d3d11 surface_end_path=native play_s=8.0 vo_drop=1 decoder_drop=0 hwdec_end=d3d11va\ncpu_s=1.02 peak_working_set_mib=458.6"
    );
    let play = |s: &str| parse(s, true, false, false, SIZE).unwrap();
    let m = play(&s);
    assert_eq!(m.status(), "drops");
    assert_eq!(m.peak, Some(458.6));
    assert_eq!(m.play_cpu, Some(0.11));
    assert_eq!(
        play(&s.replace("vo_drop=1", "")).status(),
        "missing-drop-counters"
    );
    assert_eq!(
        play(&s.replace("hwdec_end=d3d11va", "hwdec_end=no")).route,
        Route::Changed
    );
}
#[test]
fn missing_counters_and_failures_stay_blank_and_paths_stay_private() {
    let s = sample([3., 2., 1.]) + "UNTRUSTED=C:\\Private.mp4 peak_working_set_mib=NaN";
    let build = |round, result| Run {
        round,
        profile: "Default",
        play: false,
        result,
    };
    let (text, csv) = report::export(
        &[build(1, seek(&s)), build(2, Err("timeout"))],
        SIZE,
        "test",
    );
    assert!(text.contains("timeout") && text.contains("—"));
    assert!(!text.contains("Private") && !csv.contains("Private"));
    assert_eq!(csv.lines().count(), 3);
    assert!(csv.lines().all(|line| line.split(',').count() == 20));
    assert_eq!(csv.lines().nth(1).unwrap().split(',').nth(15), Some(""));
}
#[test]
fn hung_players_are_terminated() {
    let mut cmd = Command::new(env::current_exe().unwrap());
    cmd.args(["--exact", "tests::sleeper"])
        .env("ZPLAYER_TEST_SLEEP", "1");
    assert_eq!(
        capture(&mut cmd, Duration::from_millis(100)),
        Err("timeout")
    );
}
#[test]
fn sleeper() {
    if env::var_os("ZPLAYER_TEST_SLEEP").is_some() {
        thread::sleep(Duration::from_secs(10));
    }
}
