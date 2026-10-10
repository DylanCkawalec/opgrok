use op_journey_core::demo::lighthouse;
use op_journey_core::rules::check_yarn;
use op_journey_core::seal::{canonical_json, sha256_hex};
use op_journey_core::*;
use proptest::prelude::*;

fn asset(i: usize, parents: Vec<usize>) -> ImageAsset {
    ImageAsset {
        sha256: sha256_hex(&i.to_le_bytes()),
        origin: AssetOrigin::Uploaded,
        parents: parents
            .into_iter()
            .map(|p| sha256_hex(&p.to_le_bytes()))
            .collect(),
        model: None,
        seed: None,
        prompt: None,
        refs: vec![],
        license: License::CommercialOk,
        license_source_url: None,
    }
}

proptest! {
    // Seal is a function of content only: permuting assets/anchors/shots/lanes and setting layout hints never changes it.
    #[test]
    fn seal_deterministic(seed in any::<u64>(), xs in proptest::collection::vec(any::<i64>(), 5)) {
        let base = save_story(&lighthouse()).unwrap().seal;
        let mut s = lighthouse();
        let n = s.assets.len(); s.assets.rotate_left((seed as usize) % n);
        if seed & 1 == 1 { s.anchors.reverse(); s.storyboard.lanes.reverse(); }
        let m = s.storyboard.shots.len(); s.storyboard.shots.rotate_right((seed as usize >> 3) % m);
        for (sh, x) in s.storyboard.shots.iter_mut().zip(xs) { sh.layout_hint = Some(LayoutHint { x, y: -x }); }
        let b = save_story(&s).unwrap();
        prop_assert_eq!(&b.seal, &base);
        prop_assert!(seal::verify_seal(&b));
    }

    // Any change to content changes the seal.
    #[test]
    fn seal_sensitive(t in "[a-z]{1,8}") {
        let mut s = lighthouse(); s.logline.push_str(&t);
        prop_assert_ne!(save_story(&s).unwrap().seal, save_story(&lighthouse()).unwrap().seal);
    }

    // Edges only to lower indices => DAG: Yarn accepts and topo order respects every edge.
    #[test]
    fn dag_accepted(edges in proptest::collection::vec(proptest::collection::vec(any::<prop::sample::Index>(), 0..3), 1..25), rot in any::<usize>()) {
        let mut v: Vec<ImageAsset> = edges.iter().enumerate().map(|(i, ps)| {
            let mut p: Vec<usize> = if i == 0 { vec![] } else { ps.iter().map(|x| x.index(i)).collect() };
            p.sort(); p.dedup(); asset(i, p)
        }).collect();
        let n = v.len(); v.rotate_left(rot % n);
        let order = check_yarn(&v).unwrap();
        prop_assert_eq!(order.len(), v.len());
        for a in &v { for p in &a.parents {
            let pi = order.iter().position(|x| x == p).unwrap();
            let ai = order.iter().position(|x| *x == a.sha256).unwrap();
            prop_assert!(pi < ai);
        }}
        // deterministic regardless of input order
        let mut w = v.clone(); w.reverse();
        prop_assert_eq!(check_yarn(&w).unwrap(), order);
    }

    // Adding a back edge (lower -> higher index on a path) always creates a cycle that Yarn rejects.
    #[test]
    fn cycle_rejected(n in 2usize..20, k in any::<prop::sample::Index>()) {
        let mut v: Vec<ImageAsset> = (0..n).map(|i| asset(i, if i == 0 { vec![] } else { vec![i - 1] })).collect();
        let j = k.index(n - 1);
        v[j].parents.push(sha256_hex(&(n - 1).to_le_bytes()));
        prop_assert!(check_yarn(&v).is_err());
    }

    // Canonical JSON is key-order independent.
    #[test]
    fn canonical_key_order(a in any::<i32>(), b in "[a-z]{0,5}") {
        let x: serde_json::Value = serde_json::from_str(&format!(r#"{{"a":{a},"b":"{b}","c":[1,{{"z":1,"y":2}}]}}"#)).unwrap();
        let y: serde_json::Value = serde_json::from_str(&format!(r#"{{"c":[1,{{"y":2,"z":1}}],"b":"{b}","a":{a}}}"#)).unwrap();
        prop_assert_eq!(canonical_json(&x), canonical_json(&y));
    }
}
