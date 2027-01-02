//! Optional network + libmpv test for the open releases in the test notes.
//! Only the listed public titles are queried. No clips or captions are packaged.
use super::*;
use crate::mpv::{self, Event, Mpv};
use std::time::{Duration, Instant};

fn wait_frame(m: &mut Mpv) {
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until {
        match m.wait(0.1) {
            Event::Restart => return,
            Event::Failed(reason) => panic!("{reason}"),
            _ => (),
        }
    }
    panic!("timed out decoding frame");
}

#[test]
#[ignore = "Requires five open videos, internet and libmpv. See docs/online-subtitles.md"]
fn open_release_playback() {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_SUBTITLE_FIXTURES").unwrap());
    let mut count = 0;
    for (name, bytes, points) in [
        ("ed_1024.mp4", 67835590, [16., 287.8, 531.8]),
        ("sintel-2048-stereo_512kb.mp4", 77410288, [108., 229., 558.]),
        ("tears_of_steel_720p.mp4", 76435802, [26., 322., 559.5]),
        (
            "drag_ep018_11-06-52_The_Big_Seventeen_512kb.mp4",
            115286972,
            [26., 704., 1492.],
        ),
        ("Dragnet-theBigWill.mp4", 156830495, [26., 669., 1500.]),
    ] {
        let path = root.join(name);
        if !path.exists() {
            continue;
        }
        assert_eq!(path.metadata().unwrap().len(), bytes);
        let mut m = Mpv::new(mpv::library().unwrap()).unwrap();
        for (k, v) in [
            (c"vo", c"null"),
            (c"ao", c"null"),
            (c"pause", c"yes"),
            (c"sub-auto", c"no"),
            (c"config", c"no"),
        ] {
            m.option(k, v).unwrap();
        }
        m.initialize().unwrap();
        m.loadfile(path.to_str().unwrap(), false).unwrap();
        wait_frame(&mut m);
        let query = matching::with_date(
            path.file_stem().unwrap().to_str().unwrap(),
            &m.display_tag(c"metadata/by-key/title"),
            &m.display_tag(c"metadata/by-key/date"),
        );
        eprintln!("query {query}");
        let mut rows = providers::find(&path, Some(&query), "zh-CN", || false).unwrap();
        providers::rank(&mut rows, "zh-CN");
        let row = rows.into_iter().next().expect("missing candidate");
        eprintln!("{name} -> {}", row.label);
        let Reply::Loaded(sub) = download(row.target, row.label, &path).unwrap() else {
            panic!("missing file")
        };
        m.cmd(&["sub-add", sub.path.to_str().unwrap(), "select", &sub.title])
            .unwrap();
        for point in points {
            m.cmd(&["seek", &point.to_string(), "absolute+exact"])
                .unwrap();
            wait_frame(&mut m);
            let t = m.time_pos();
            let start = m.read_number(c"sub-start");
            let end = m.read_number(c"sub-end");
            eprintln!("frame={t:.3} cue={start:.3}..{end:.3}");
            assert!(
                (t - point).abs() < 0.1
                    && !m.get(c"sub-text").trim().is_empty()
                    && start <= t
                    && t < end
            );
        }
        count += 1;
        thread::sleep(Duration::from_secs(2));
    }
    assert!(count > 0, "no test releases found");
    eprintln!("verified {count} files");
}

#[test]
#[ignore = "Four additional public-domain videos. Reports misses without treating them as playback."]
fn additional_releases() {
    play_files(&[
        "MoviePowderPresentsHisGirlFriday_512kb.mp4",
        "TheCaseoftheCunninghamHeritage_512kb.mp4",
        "Kumo to chûrippu (1943).mp4",
        "Momotaro no umiwashi (1943).mp4",
    ]);
}

#[test]
#[ignore = "Three more public domain releases, libmpv and network"]
fn extended_releases() {
    play_files(&[
        "TheCaseofLadyBeryl_512kb.mp4",
        "TheCaseoftheShyBallerina_512kb.mp4",
        "night_of_the_living_dead_512kb.mp4",
    ]);
}

#[test]
#[ignore = "Four public-domain shorts, internet and libmpv"]
fn shorts_playback() {
    play_files(&[
        "superman_1941_512kb.mp4",
        "Popeye_forPresident_512kb.mp4",
        "Felix_BoldKingCole_512kb.mp4",
        "bb_and_grampy_512kb.mp4",
    ]);
}

#[test]
#[ignore = "Public domain short, original and full title of the same print"]
fn sindbad_playback() {
    probe_files(
        true,
        &[
            "POPEYE meets Sindbad The Sailor (1936).mp4",
            "Popeye the Sailor Meets Sindbad the Sailor (1936).mp4",
        ],
    );
}

#[test]
#[ignore = "Charade (1963), internet and libmpv"]
fn charade_playback() {
    play_files(&["Charade (1963).mp4"]);
}

fn play_files(files: &[&str]) {
    probe_files(false, files)
}
fn probe_files(allow_incomplete: bool, files: &[&str]) {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_SUBTITLE_FIXTURES").unwrap());
    for name in files {
        let path = root.join(name);
        assert!(path.is_file());
        let mut m = Mpv::new(mpv::library().unwrap()).unwrap();
        for (k, v) in [
            (c"vo", c"null"),
            (c"ao", c"null"),
            (c"pause", c"yes"),
            (c"sub-auto", c"no"),
            (c"config", c"no"),
        ] {
            m.option(k, v).unwrap();
        }
        m.initialize().unwrap();
        m.loadfile(path.to_str().unwrap(), false).unwrap();
        wait_frame(&mut m);
        let query = matching::with_date(
            path.file_stem().unwrap().to_str().unwrap(),
            &m.display_tag(c"metadata/by-key/title"),
            &m.display_tag(c"metadata/by-key/date"),
        );
        let duration = m.read_number(c"duration");
        eprintln!("{name} query={query} duration={duration:.2}");
        let find = |query| providers::find(&path, query, "zh-CN", || false);
        let mut rows = find(None).unwrap();
        eprintln!("fingerprint/local {}", rows.len());
        if rows.is_empty() {
            rows = find(Some(&query)).unwrap();
        }
        providers::rank(&mut rows, "zh-CN");
        let Some(row) = rows.first() else {
            eprintln!("no candidate");
            for f in [0.1, 0.5, 0.9] {
                m.cmd(&["seek", &(f * duration).to_string(), "absolute+exact"])
                    .unwrap();
                wait_frame(&mut m);
                assert!((m.time_pos() - f * duration).abs() < 0.15);
            }
            continue;
        };
        let loaded = try_load(
            (row.target.clone(), row.label.clone()),
            alternatives(&rows, 0),
            &path,
            duration,
            &AtomicBool::new(false),
        );
        if allow_incomplete && matches!(loaded, Err(INVALID)) {
            eprintln!("no usable track, rejected: {}", row.label);
            continue;
        }
        let Reply::Loaded(sub) = loaded.unwrap() else {
            panic!("no subtitle")
        };
        let bytes = fs::read(&sub.path).unwrap();
        let starts = sync::starts(std::str::from_utf8(&bytes).unwrap());
        eprintln!(
            "{} Chinese={} cues={}",
            sub.title,
            index::chinese(&bytes),
            starts.len()
        );
        assert!(starts.len() > 20);
        m.cmd(&["sub-add", sub.path.to_str().unwrap(), "select", &sub.title])
            .unwrap();
        if sub.check_audio
            && let Some(job) = Job::start(&m, &sub)
        {
            let limit = Instant::now() + Duration::from_secs(12);
            while !job.finished() {
                assert!(Instant::now() < limit);
                m.wait(0.05);
            }
            let changed = job.apply(&m);
            eprintln!(
                "audio applied={changed} delay={:.3}",
                m.read_number(c"sub-delay")
            );
        }
        for i in [starts.len() / 10, starts.len() / 2, starts.len() * 9 / 10] {
            let point = starts[i] as f64 / 1000. + 0.22 + m.read_number(c"sub-delay");
            m.cmd(&["seek", &point.to_string(), "absolute+exact"])
                .unwrap();
            wait_frame(&mut m);
            eprintln!(
                "frame={:.3} cue={:.3}..{:.3}",
                m.time_pos(),
                m.read_number(c"sub-start"),
                m.read_number(c"sub-end")
            );
            assert!((m.time_pos() - point).abs() < 0.12 && !m.get(c"sub-text").trim().is_empty());
        }
    }
}

// No user credentials or videos. Keep one row per attempt, including failures.
#[test]
#[ignore = "Live provider canaries on public works. Capture with --nocapture"]
fn public_source_health() {
    use std::time::UNIX_EPOCH;
    let probe = |name: &str, check: &dyn Fn() -> Result<usize>| {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let now = Instant::now();
        let (state, count) = match check() {
            Ok(0) => ("empty", 0),
            Ok(n) => ("ok", n),
            Err(AUTH) => ("restricted", 0),
            Err(INVALID) => ("invalid", 0),
            Err(_) => ("unavailable", 0),
        };
        eprintln!(
            "PROBE,{timestamp},{name},{state},{count},{}",
            now.elapsed().as_millis()
        );
    };
    let count = |rows: Vec<Candidate>| -> Result<usize> {
        let Some(row) = rows.into_iter().next() else {
            return Ok(0);
        };
        let Reply::Loaded(sub) = load(row.target, row.label, Path::new(""), 96. * 60.)? else {
            return Err(INVALID);
        };
        let text = fs::read_to_string(&sub.path).map_err(|_| INVALID)?;
        Ok(sync::starts(&text).len())
    };
    probe("Shooter", &|| providers::canary());
    probe("Cinemeta", &|| index::catalog_canary());
    probe("TVmaze", &|| index::tv_canary());
    probe("Anime-Kitsu", &|| index::alias_canary());
    probe("RosettaSubs", &|| {
        let mut rows = vec![];
        rosetta::supplement("tt15222080", 1, 3, "Blue Lock", &mut rows)?;
        Ok(rows.len())
    });
    probe("OpenSubtitles-v3", &|| count(index::sub_canary()?));
    probe("TheSubtitleDB", &|| {
        count(index_db::lookup(
            "movie/tt0063350",
            "Night of the Living Dead",
            None,
            "zh-CN",
        )?)
    });
    probe("Commons", &|| count(catalog::canary()?));
}

#[test]
#[ignore = "Re-cut His Girl Friday with a retimed embedded English track"]
fn live_segmented() {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_TIMING_FIXTURES").unwrap());
    segmented(root.join("cut.mp4"), root.join("hgf.srt"), false);
}

#[test]
#[ignore = "Remuxed edited film, with no sibling subtitles"]
fn live_mkv_playback() {
    let root = PathBuf::from(std::env::var_os("ZPLAYER_MKV_FIXTURES").unwrap());
    segmented(root.join("edited.mkv"), root.join("cut.srt"), true);
}

fn segmented(video: PathBuf, original: PathBuf, strict: bool) {
    let original = fs::read(original).unwrap();
    let mut sub = Subtitle::save(&original, 0).unwrap();
    sub.check_audio = true;
    if strict {
        let text = std::str::from_utf8(&original).unwrap();
        let starts = sync::starts(text);
        let mut evidence = sync::Evidence::default();
        let wrong: Vec<_> = starts
            .iter()
            .rev()
            .map(|s| starts.last().unwrap() - s)
            .collect();
        assert!(sync::align_parsed(&video, &mut sub, 5300., &mut evidence, text, &wrong).is_err());
        assert!(sync::align_parsed(&video, &mut sub, 5300., &mut evidence, text, &starts).unwrap());
    } else {
        sync::align(&video, &mut sub).expect("two supported edits");
    }
    assert!(!sub.check_audio && sub.delay_ms == 0);
    let old = sync::starts(std::str::from_utf8(&original).unwrap());
    let new = sync::starts(&fs::read_to_string(&sub.path).unwrap());
    assert_eq!(new.len(), old.len());
    let mut wrong = 0;
    for (&a, &b) in old.iter().zip(&new) {
        let expected = match a {
            0..1862000 => 0,
            1862000..3404000 => 7000,
            _ => 3000,
        };
        if (b - a - expected).abs() > 350 {
            wrong += 1;
        }
    }
    eprintln!("edited cues={} outside 350ms={wrong}", old.len());
    assert_eq!(wrong, 0);
    let mut m = Mpv::new(mpv::library().unwrap()).unwrap();
    for (k, v) in [
        (c"vo", c"null"),
        (c"ao", c"null"),
        (c"pause", c"yes"),
        (c"sub-auto", c"no"),
        (c"config", c"no"),
    ] {
        m.option(k, v).unwrap();
    }
    m.initialize().unwrap();
    m.loadfile(video.to_str().unwrap(), false).unwrap();
    wait_frame(&mut m);
    m.cmd(&["sub-add", sub.path.to_str().unwrap(), "select"])
        .unwrap();
    for (t, d) in [(580.449, 0.), (2783.409, 7.), (4755.489, 3.)] {
        let point = t + d + 0.55;
        m.cmd(&["seek", &point.to_string(), "absolute+exact"])
            .unwrap();
        wait_frame(&mut m);
        eprintln!(
            "expected={} frame={} actual={}",
            t + d,
            m.time_pos(),
            m.read_number(c"sub-start")
        );
        assert!((m.time_pos() - point).abs() < 0.36 && !m.get(c"sub-text").trim().is_empty());
    }
}

// Fixed archive.org derivatives. Original bytes, descriptive local filenames.
// A frame and a caption at the same timestamp do not prove translation accuracy.
#[test]
#[ignore = "Six public-domain features, network, libmpv and ZPLAYER_ARCHIVE_FIXTURES"]
fn archive_features() {
    let dir = PathBuf::from(std::env::var_os("ZPLAYER_ARCHIVE_FIXTURES").unwrap());
    assert!(!providers::configured(Source::Assrt) && !providers::configured(Source::Open));
    for (name, len) in [
        ("The Snow Creature 1954", 308586642),
        ("The Triumph of Sherlock Holmes 1935", 343162941),
        ("Torture Ship 1939", 212615464),
        ("The Woman Condemned 1934", 279447431),
        ("The Nut Farm 1935", 304858022),
        ("The Phantom Planet 1961", 357396567),
    ] {
        let path = dir.join(format!("{name}.mp4"));
        assert_eq!(path.metadata().unwrap().len(), len);
        let mut m = Mpv::new(mpv::library().unwrap()).unwrap();
        for (k, v) in [
            (c"vo", c"null"),
            (c"ao", c"null"),
            (c"pause", c"yes"),
            (c"sub-auto", c"no"),
            (c"config", c"no"),
        ] {
            m.option(k, v).unwrap()
        }
        m.initialize().unwrap();
        m.loadfile(path.to_str().unwrap(), false).unwrap();
        wait_frame(&mut m);
        let duration = m.read_number(c"duration");
        assert!(duration > 2400.);
        let mut pts = vec![];
        for ratio in [0.1, 0.5, 0.9] {
            let position = duration * ratio;
            m.cmd(&["seek", &position.to_string(), "absolute+exact"])
                .unwrap();
            wait_frame(&mut m);
            assert!((m.time_pos() - position).abs() < 0.16);
            pts.push(m.time_pos());
        }
        eprintln!("FILE {name} duration={duration:.2} frames={pts:.2?}");
        let phrase = matching::with_date(name, "", "");
        for title in [None, Some(phrase.as_str())] {
            let mut rows = match providers::find(&path, title, "zh-CN", || false) {
                Ok(rows) => rows,
                Err(e) => {
                    eprintln!("LOOKUP {title:?} error={e}");
                    continue;
                }
            };
            if title.is_some() {
                providers::rank_release(&mut rows, "zh-CN", name)
            } else {
                providers::rank(&mut rows, "zh-CN")
            }
            eprintln!("LOOKUP {title:?} count={}", rows.len());
            let Some(top) = rows.first() else { continue };
            let result = try_load(
                (top.target.clone(), top.label.clone()),
                alternatives(&rows, 0),
                &path,
                duration,
                &AtomicBool::new(false),
            );
            let Ok(Reply::Loaded(sub)) = result else {
                eprintln!("NOT LOADED {:?}", result.err());
                continue;
            };
            let bytes = fs::read(&sub.path).unwrap();
            let times = sync::starts(std::str::from_utf8(&bytes).unwrap());
            let chinese = index::chinese(&bytes);
            eprintln!(
                "TRACK {} Chinese={chinese} cues={} last={:?}",
                sub.title,
                times.len(),
                times.last()
            );
            if times.len() < 20 {
                continue;
            }
            m.cmd(&["sub-add", sub.path.to_str().unwrap(), "select", &sub.title])
                .unwrap();
            m.cmd(&[
                "set",
                "sub-delay",
                &(sub.delay_ms as f64 / 1000.).to_string(),
            ])
            .unwrap();
            let mut visible = 0;
            for i in [times.len() / 10, times.len() / 2, times.len() * 9 / 10] {
                let t = (times[i] + sub.delay_ms) as f64 / 1000. + 0.18;
                if !(0.0..duration).contains(&t) {
                    continue;
                }
                m.cmd(&["seek", &t.to_string(), "absolute+exact"]).unwrap();
                wait_frame(&mut m);
                if !m.get(c"sub-text").trim().is_empty() {
                    visible += 1
                }
            }
            eprintln!("VISIBLE={visible}/3");
            if chinese && visible == 3 {
                break;
            }
        }
    }
}
