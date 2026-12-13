// Tests for downloading from dynamic MPD streams
//
// To run tests while enabling printing to stdout/stderr
//
//    cargo test --test dynamic -- --show-output
//
//
// Note that we can't really do file size checks on dynamic streams, because depending on the
// streamed content when we are downloading the compressed size may differ.

pub mod common;
use std::fs;
use std::env;
use ffprobe::ffprobe;
use file_format::FileFormat;
use dash_mpd::DashDownloader;
use common::{check_media_duration, check_media_duration_relaxed, setup_logging};


// This is a "pseudo-live" stream, a dynamic MPD manifest for which all media segments are already
// available at the time of download. Though we are not able to correctly download a genuinely live
// stream (we don't implement the clock functionality needed to wait until segments become
// progressively available), we are able to download pseudo-live stream if the
// allow_live_streaming() method is enabled.
#[tokio::test]
async fn test_dl_dynamic_stream() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://livesim2.dashif.org/livesim2/segtimeline_1/testpic_2s/Manifest.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-manifest.mp4");
    DashDownloader::new(mpd_url)
        .worst_quality()
        .allow_live_streams(true)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(out).unwrap();
    assert_eq!(meta.streams.len(), 2);
    let stream = &meta.streams[0];
    assert_eq!(stream.codec_type, Some(String::from("video")));
    assert_eq!(stream.codec_name, Some(String::from("h264")));
    let stream = &meta.streams[1];
    assert_eq!(stream.codec_type, Some(String::from("audio")));
    assert_eq!(stream.codec_name, Some(String::from("aac")));
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}

// A second dynamic (live) stream to test.
#[tokio::test]
async fn test_dl_dynamic_vos360() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://cdn-vos-ppp-01.vos360.video/Content/DASH_DASHCLEAR2/Live/channel(PPP-LL-2DASH)/master.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-vos360.mp4");
    DashDownloader::new(mpd_url)
        .worst_quality()
        .allow_live_streams(true)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(out).unwrap();
    assert_eq!(meta.streams.len(), 2);
    let stream = &meta.streams[0];
    assert_eq!(stream.codec_type, Some(String::from("video")));
    assert_eq!(stream.codec_name, Some(String::from("h264")));
    let stream = &meta.streams[1];
    assert_eq!(stream.codec_type, Some(String::from("audio")));
    assert_eq!(stream.codec_name, Some(String::from("aac")));
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}

// A third dynamic (live) stream to test. Disabled because the received content length is unreliable.
#[ignore]
#[tokio::test]
async fn test_dl_dynamic_5cents() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://wj78dp5elq5r-hls-live.5centscdn.com/72_push_4276_001/streamtester/manifest.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-5cents.mp4");
    DashDownloader::new(mpd_url)
        .worst_quality()
        .allow_live_streams(true)
        .without_content_type_checks()
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(out).unwrap();
    assert_eq!(meta.streams.len(), 2);
    let stream = &meta.streams[0];
    assert_eq!(stream.codec_type, Some(String::from("video")));
    assert_eq!(stream.codec_name, Some(String::from("h264")));
    let stream = &meta.streams[1];
    assert_eq!(stream.codec_type, Some(String::from("audio")));
    assert_eq!(stream.codec_name, Some(String::from("aac")));
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}


// This is a really live stream, for which we only download a certain number of seconds.
// Only a small download, so we can run it on CI infrastructure.
#[tokio::test]
async fn test_dl_dynamic_forced_duration() {
    setup_logging();
    let mpd_url = "https://livesim2.dashif.org/livesim2/ato_inf/testpic_2s/Manifest.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-6s.mp4");
    DashDownloader::new(mpd_url)
        .worst_quality()
        .verbosity(2)
        .allow_live_streams(true)
        .force_duration(6.5)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(&out).unwrap();
    assert_eq!(meta.streams.len(), 2);
    let stream = &meta.streams[0];
    assert_eq!(stream.codec_type, Some(String::from("video")));
    assert_eq!(stream.codec_name, Some(String::from("h264")));
    assert_eq!(stream.width, Some(640));
    let stream = &meta.streams[1];
    assert_eq!(stream.codec_type, Some(String::from("audio")));
    assert_eq!(stream.codec_name, Some(String::from("aac")));
    // FIXME we are seeing 1 here
    check_media_duration_relaxed(&out, 6.0);
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}


#[tokio::test]
async fn test_dl_lowlatency_forced_duration() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://akamaibroadcasteruseast.akamaized.net/cmaf/live/657078/akasource/out.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-11s-ll.mp4");
    DashDownloader::new(mpd_url)
        .worst_quality()
        .allow_live_streams(true)
        .force_duration(11.0)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(&out).unwrap();
    assert_eq!(meta.streams.len(), 2);
    let stream = &meta.streams[0];
    assert_eq!(stream.codec_type, Some(String::from("video")));
    assert_eq!(stream.codec_name, Some(String::from("h264")));
    assert_eq!(stream.width, Some(1280));
    let stream = &meta.streams[1];
    assert_eq!(stream.codec_type, Some(String::from("audio")));
    assert_eq!(stream.codec_name, Some(String::from("aac")));
    check_media_duration_relaxed(&out, 11.0);
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}


// Possible alternatives:
//  served by Akamai: http://a.files.bbci.co.uk/media/live/manifesto/audio/simulcast/dash/nonuk/dash_low/ak/bbc_world_service.mpd
//  served by Cloudfront: http://a.files.bbci.co.uk/ms6/live/3441A116-B12E-4D2F-ACA8-C1984642FA4B/audio/simulcast/dash/nonuk/pc_hd_abr_v2/cf/bbc_radio_one.mpd
#[tokio::test]
async fn test_dl_bbcws_dynamic() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "http://a.files.bbci.co.uk/ms6/live/3441A116-B12E-4D2F-ACA8-C1984642FA4B/audio/simulcast/dash/nonuk/pc_hd_abr_v2/ak/bbc_world_service.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-bbcws.mp4");
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.10 Safari/605.1.1")
        .build()
        .expect("creating HTTP client");
    DashDownloader::new(mpd_url)
        .with_http_client(client)
        .worst_quality()
        .allow_live_streams(true)
        .audio_only()
        .force_duration(25.0)
        .sleep_between_requests(7)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Audio);
    let meta = ffprobe(&out).unwrap();
    assert_eq!(meta.streams.len(), 1);
    let stream = &meta.streams[0];
    assert_eq!(stream.codec_type, Some(String::from("audio")));
    assert_eq!(stream.codec_name, Some(String::from("aac")));
    check_media_duration_relaxed(&out, 25.0);
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}



#[tokio::test]
async fn test_dl_ustreaming_lldynamic() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://demo.unified-streaming.com/k8s/low-latency/stable/channel1/channel1.isml/.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-ll-ustreaming.mp4");
    let client = reqwest::Client::builder()
        .build()
        .expect("creating HTTP client");
    DashDownloader::new(mpd_url)
        .with_http_client(client)
        .worst_quality()
        .sandbox(true)
        .allow_live_streams(true)
        .force_duration(21.0)
        .sleep_between_requests(1)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(&out).unwrap();
    assert_eq!(meta.streams.len(), 2);
    let video = meta.streams.iter()
        .find(|s| s.codec_type.eq(&Some(String::from("video"))))
        .expect("finding video stream");
    assert_eq!(video.codec_name, Some(String::from("h264")));
    let audio = meta.streams.iter()
        .find(|s| s.codec_type.eq(&Some(String::from("audio"))))
        .expect("finding audio stream");
    assert_eq!(audio.codec_name, Some(String::from("aac")));
    check_media_duration_relaxed(&out, 21.0);
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}


// This stream seems dead as of 202612
#[ignore]
#[tokio::test]
async fn test_dl_ustreaming_testimg() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://demo.unified-streaming.com/k8s/live/scte35.isml/.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-ll-testimage.mp4");
    let client = reqwest::Client::builder()
        .build()
        .expect("creating HTTP client");
    DashDownloader::new(mpd_url)
        .with_http_client(client)
        .worst_quality()
        .sandbox(true)
        .allow_live_streams(true)
        .audio_only()
        .force_duration(48.0)
        .sleep_between_requests(1)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Audio);
    let meta = ffprobe(&out).unwrap();
    assert_eq!(meta.streams.len(), 1);
    let audio = meta.streams.iter()
        .find(|s| s.codec_type.eq(&Some(String::from("audio"))))
        .expect("finding audio stream");
    assert_eq!(audio.codec_name, Some(String::from("aac")));
    check_media_duration_relaxed(&out, 48.0);
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}



// This MPD created with Broadpeak BkS350 Origin Packager
#[tokio::test]
async fn test_dl_broadpeak_cycling() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://origin.broadpeak.io/bpk-tv/cycling/default/index.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-broadpeak.mp4");
    let client = reqwest::Client::builder()
        .build()
        .expect("creating HTTP client");
    DashDownloader::new(mpd_url)
        .with_http_client(client)
        .worst_quality()
        .sandbox(true)
        .allow_live_streams(true)
        .force_duration(23.0)
        .sleep_between_requests(1)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(&out).unwrap();
    assert_eq!(meta.streams.len(), 2);
    let video = meta.streams.iter()
        .find(|s| s.codec_type.eq(&Some(String::from("video"))))
        .expect("finding video stream");
    assert_eq!(video.codec_name, Some(String::from("h264")));
    let audio = meta.streams.iter()
        .find(|s| s.codec_type.eq(&Some(String::from("audio"))))
        .expect("finding audio stream");
    assert_eq!(audio.codec_name, Some(String::from("aac")));
    check_media_duration_relaxed(&out, 23.0);
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}


#[tokio::test]
async fn test_dl_broadpeak_lowlat() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://explo.broadpeak.tv:8343/bpk-tv/spring/lowlat/index_timeline.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-broadpeak-lowlat.mp4");
    let client = reqwest::Client::builder()
        .build()
        .expect("creating HTTP client");
    DashDownloader::new(mpd_url)
        .with_http_client(client)
        .worst_quality()
        .sandbox(true)
        .allow_live_streams(true)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(&out).unwrap();
    assert_eq!(meta.streams.len(), 2);
    let video = meta.streams.iter()
        .find(|s| s.codec_type.eq(&Some(String::from("video"))))
        .expect("finding video stream");
    assert_eq!(video.codec_name, Some(String::from("h264")));
    let audio = meta.streams.iter()
        .find(|s| s.codec_type.eq(&Some(String::from("audio"))))
        .expect("finding audio stream");
    assert_eq!(audio.codec_name, Some(String::from("aac")));
    check_media_duration(&out, 30.0);
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}



// This test URL generated at https://livesim.dashif.org/urlgen/
#[ignore] // the media segments are not online
#[tokio::test]
async fn test_dl_livesim_start_stop() {
    setup_logging();
    if env::var("CI").is_ok() {
        return;
    }
    let mpd_url = "https://livesim.dashif.org/livesim2/start_1784463843/stop_1784463871/scte35_2/WAVE/vectors/cfhd_sets/12.5_25_50/t1/2022-10-17/stream.mpd";
    let mut tmpd = tempfile::tempdir().unwrap();
    tmpd.disable_cleanup(env::var("TEST_PERSIST_FILES").is_ok());
    let out = tmpd.path().join("dynamic-livesim2-start-stop.mp4");
    let client = reqwest::Client::builder()
        .build()
        .expect("creating HTTP client");
    DashDownloader::new(mpd_url)
        .with_http_client(client)
        .sandbox(true)
        .allow_live_streams(true)
        .download_to(&out).await
        .unwrap();
    let format = FileFormat::from_file(&out).unwrap();
    assert_eq!(format, FileFormat::Mpeg4Part14Video);
    let meta = ffprobe(&out).unwrap();
    assert_eq!(meta.streams.len(), 1);
    let video = meta.streams.iter()
        .find(|s| s.codec_type.eq(&Some(String::from("video"))))
        .expect("finding video stream");
    assert_eq!(video.codec_name, Some(String::from("h264")));
    check_media_duration(&out, 28.0);
    let entries = fs::read_dir(tmpd.path()).unwrap();
    let count = entries.count();
    assert_eq!(count, 1, "Expecting a single output file, got {count}");
}


// Test streams to add:
//   https://d24rwxnt7vw9qb.cloudfront.net/v1/dash/e6d234965645b411ad572802b6c9d5a10799c9c1/All_Reference_Streams/4577dca5f8a44756875ab5cc913cd1f1/index.mpd
//
