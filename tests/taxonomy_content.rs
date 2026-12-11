//! Content-level guarantees for the structured lure taxonomy. The build
//! script already fails on an unknown slug; these tests keep the index pages
//! from silently losing a whole family or a post's type/family pairing.

use fishing_notes::content::load_posts;
use fishing_notes::taxonomy;

#[test]
fn every_declared_taxonomy_value_is_known() {
  for post in load_posts() {
    let warnings = taxonomy::validate(
      &post.meta.lure_family,
      &post.meta.lure_type,
      &post.meta.target,
      &post.meta.technique,
    );
    assert!(warnings.is_empty(), "{}: {warnings:?}", post.slug.as_str());
  }
}

#[test]
fn every_lure_type_has_a_declared_family() {
  for post in load_posts() {
    for ty in &post.meta.lure_type {
      let known = taxonomy::lure_type(ty).expect("validated by the previous test");
      assert!(
        post.meta.lure_family.iter().any(|f| f == known.family),
        "{} declares type `{ty}` but not family `{}`",
        post.slug.as_str(),
        known.family
      );
    }
  }
}

#[test]
fn every_family_has_at_least_one_post() {
  let posts = load_posts();
  for family in taxonomy::FAMILIES {
    assert!(
      posts
        .iter()
        .any(|p| p.meta.lure_family.iter().any(|f| f == family.slug)),
      "family `{}` has no published posts",
      family.slug
    );
  }
}
