//! Story folder export. Renderers are pure (bundle -> string); `write_story_folder` is the only IO in the crate.
use crate::model::*;
use crate::seal;
use std::path::Path;

/// Fountain screenplay (https://fountain.io), projected from the bundle.
pub fn render_fountain(b: &StoryBundle) -> String {
    let mut s = format!(
        "Title: {}\nCredit: OP-JOURNEY\nDraft date: sealed {}\n\n",
        b.title,
        &b.seal[..12]
    );
    for sc in &b.screenplay {
        s.push_str(&format!("{}\n\n", sc.heading.to_uppercase()));
        for beat in &sc.beats {
            s.push_str(&format!("{}\n\n", beat.action));
            for d in &beat.dialogue {
                s.push_str(&d.character.to_uppercase());
                s.push('\n');
                if let Some(p) = &d.parenthetical {
                    s.push_str(&format!("({p})\n"));
                }
                s.push_str(&format!("{}\n\n", d.line));
            }
            for n in &beat.notes {
                s.push_str(&format!("[[{}]]\n\n", n.text));
            }
        }
    }
    s
}

fn csv(field: &str) -> String {
    if field.contains([',', '"', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Film shot list (CSV), Action-lane shots with specs, in projection order.
pub fn render_shots_csv(b: &StoryBundle) -> String {
    let mut s = String::from("shot_no,shot_id,scene_id,lane_id,t_start_ms,duration_ms,angle,lens_mm,movement,cut_before,start_frame_sha,end_frame_sha,note\n");
    let mut n = 0;
    for sh in &b.shots {
        let Some(sp) = &sh.spec else { continue };
        n += 1;
        let row = [
            n.to_string(),
            sh.id.clone(),
            sh.scene_id.clone().unwrap_or_default(),
            sh.lane_id.clone(),
            sh.t_start_ms.to_string(),
            sp.duration_ms.to_string(),
            sp.angle.clone(),
            sp.lens_mm.to_string(),
            sp.movement.clone(),
            sh.cut_before.to_string(),
            sp.start_frame_sha.clone(),
            sp.end_frame_sha.clone(),
            sh.note.clone().unwrap_or_default(),
        ];
        s.push_str(&row.iter().map(|f| csv(f)).collect::<Vec<_>>().join(","));
        s.push('\n');
    }
    s
}

/// Context for the GRAVY engine (residual input only; GRAVY must still attest anything it builds from it).
pub fn render_gravy_context(b: &StoryBundle) -> String {
    let v = serde_json::json!({
        "schema": "op-journey.gravy-context.v1",
        "story_id": b.story_id, "story_seal": b.seal, "kind": b.kind, "title": b.title, "logline": b.logline,
        "starting_scene_sha": b.starting_scene_sha,
        "anchors": b.anchors.iter().map(|a| serde_json::json!({"id": a.id, "kind": a.kind, "name": a.name, "bible": a.bible, "version_sha": a.version_sha, "canonical": a.canonical})).collect::<Vec<_>>(),
        "scenes": b.screenplay.iter().map(|s| serde_json::json!({"id": s.id, "heading": s.heading,
            "shot_ids": s.beats.iter().flat_map(|bt| bt.shot_ids.clone()).collect::<Vec<_>>(),
            "notes": s.beats.iter().flat_map(|bt| bt.notes.iter().map(|n| n.text.clone())).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "asset_shas": b.assets.iter().map(|a| a.sha256.clone()).collect::<Vec<_>>(),
        "attestation": "residual: GRAVY must compile + smoke + attest before any E/T mutation (STABILITY_AXIOMS P2/P4)"
    });
    seal::canonical_json(&v) + "\n"
}

/// Files in a story folder, name -> bytes. Pure.
pub fn story_files(b: &StoryBundle) -> Vec<(&'static str, String)> {
    let manifest = serde_json::to_string_pretty(b).expect("bundle") + "\n";
    vec![
        ("manifest.json", manifest),
        (
            "STORY.seal",
            format!("{}  op-journey.story-bundle.v1\n", b.seal),
        ),
        ("screenplay.fountain", render_fountain(b)),
        ("shots.csv", render_shots_csv(b)),
        ("gravy-context.json", render_gravy_context(b)),
    ]
}

/// Write the folder. Refuses a bundle whose seal does not verify. Returns (name, sha256) per file.
pub fn write_story_folder(b: &StoryBundle, dir: &Path) -> std::io::Result<Vec<(String, String)>> {
    if !seal::verify_seal(b) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "seal does not verify",
        ));
    }
    std::fs::create_dir_all(dir)?;
    let mut out = vec![];
    for (name, body) in story_files(b) {
        std::fs::write(dir.join(name), body.as_bytes())?;
        out.push((name.to_string(), seal::sha256_hex(body.as_bytes())));
    }
    Ok(out)
}
