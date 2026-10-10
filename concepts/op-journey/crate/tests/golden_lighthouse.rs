//! Golden: CONCEPT-PACK Demo A "The Lighthouse" -> rules -> statement -> sealed bundle -> folder.
use op_journey_core::demo::{lighthouse, lighthouse_s2_statement};
use op_journey_core::*;

const GOLDEN_SEAL: &str = include_str!("golden/lighthouse.seal");

#[test]
fn lighthouse_previs_end_to_end() {
    let story = lighthouse();
    assert!(validate_story(&story).is_empty());
    authorize_video_job(&story, &lighthouse_s2_statement()).expect("s2 job authorized");
    let b = save_story(&story).expect("sealed");
    if std::env::var("OPJ_BLESS").is_ok() {
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/lighthouse.seal"),
            format!("{}\n", b.seal),
        )
        .unwrap();
    }
    assert_eq!(
        b.seal,
        GOLDEN_SEAL.trim(),
        "golden seal drifted (re-bless with OPJ_BLESS=1 only if intended)"
    );
    let dir = std::env::temp_dir().join(format!("opj-golden-{}", std::process::id()));
    let files = export::write_story_folder(&b, &dir).unwrap();
    let names: Vec<_> = files.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        [
            "manifest.json",
            "STORY.seal",
            "screenplay.fountain",
            "shots.csv",
            "gravy-context.json"
        ]
    );
    let back: StoryBundle =
        serde_json::from_slice(&std::fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(back, b);
    assert!(seal::verify_seal(&back));
    let csv = std::fs::read_to_string(dir.join("shots.csv")).unwrap();
    assert_eq!(csv.lines().count(), 4); // header + s1,s2,s3
    assert!(csv.contains(",wide,24,slow push,"));
    let fountain = std::fs::read_to_string(dir.join("screenplay.fountain")).unwrap();
    assert!(
        fountain.contains("EXT. LIGHTHOUSE - DUSK")
            && fountain.contains("KEEPER\n(quiet)\nNot tonight.")
    );
    // export twice -> byte-identical files
    let again = export::write_story_folder(&b, &dir).unwrap();
    assert_eq!(files, again);
    let mut tampered = b.clone();
    tampered.logline.clear();
    assert!(export::write_story_folder(&tampered, &dir).is_err());
    std::fs::remove_dir_all(&dir).ok();
}
