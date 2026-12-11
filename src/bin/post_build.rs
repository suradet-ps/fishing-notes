//! Emit one static `dist/post/<slug>/index.html` per published post, plus
//! `dist/about`, `dist/lures`, and one `dist/lure/<family>/index.html` per
//! taxonomy family.
//!
//! GitHub Pages (and Facebook's crawler) only serve files that physically
//! exist, so a history-mode SPA route like `/post/<slug>` would otherwise hit
//! the generic `404.html` fallback. This binary copies the already-built
//! `dist/index.html` (with its hashed JS/CSS) into `dist/post/<slug>/` and
//! swaps the static Open Graph / Twitter / `<title>` tags for per-post values.
//! Real browsers still boot the SPA; crawlers now get a 200 page with the
//! right share card.
//!
//! Posts are loaded through the same `fishing_notes::content` code the app uses,
//! so slugs and frontmatter can never drift between the site and these pages.
//! Run as a CI step after `trunk build` (see `.github/workflows/deploy.yml`).

use std::fs;
use std::path::Path;

use fishing_notes::content::load_posts;
use fishing_notes::site;
use fishing_notes::taxonomy;
use fishing_notes::xml;

fn main() {
  let template = fs::read_to_string("dist/index.html")
    .unwrap_or_else(|e| panic!("cannot read dist/index.html: {e}"));

  for post in load_posts() {
    let url = format!("{}/post/{}", site::SITE_URL, post.slug);
    let image = post
      .cover
      .as_ref()
      .and_then(|cover| site::share_image_url(&cover.src));
    let page = render(
      &template,
      &post.meta.title,
      &post.meta.description,
      &url,
      "article",
      image.as_deref(),
    );
    let dir = Path::new("dist").join("post").join(post.slug.as_str());
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("cannot create {}: {e}", dir.display()));
    let path = dir.join("index.html");
    fs::write(&path, page).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
    println!("post_build: wrote {}", path.display());
  }

  write_about(&template);
  write_lures(&template);
}

/// Emit a real 200 page for `/about` so crawlers and share cards do not see
/// the SPA 404 fallback (the sitemap already lists this URL).
fn write_about(template: &str) {
  let description = "Fishing Notes คือบันทึกการตกปลาเหยื่อปลอมจากคลิปโปรญี่ปุ่น \
                      ครอบคลุมซีบาส แบส อีจิ้ง และเท็นยะ ตั้งแต่พื้นฐานจนถึงเทคนิคหน้างาน";
  let url = format!("{}/about", site::SITE_URL);
  let page = render(template, "เกี่ยวกับ", description, &url, "website", None);
  let dir = Path::new("dist").join("about");
  fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("cannot create {}: {e}", dir.display()));
  let path = dir.join("index.html");
  fs::write(&path, page).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
  println!("post_build: wrote {}", path.display());
}

/// Emit `/lures` plus one static shell for every family in the taxonomy. The
/// page itself is rendered by the SPA; the files exist so direct links and
/// crawlers get a 200 response with the correct title and share metadata.
fn write_lures(template: &str) {
  let url = format!("{}/lures", site::SITE_URL);
  let page = render(
    template,
    "หมวดเหยื่อ",
    "เลือกอ่านบทความตามประเภทเหยื่อปลอม — สปูน มินน่อว์ แคร้งค์เบท เมทัลไวเบรชัน เหยื่อผิวน้ำ จิก ซอฟต์พลาสติก อีจิ และอื่น ๆ",
    &url,
    "website",
    None,
  );
  write_page("lures", &page);

  for family in taxonomy::FAMILIES {
    let url = format!("{}/lure/{}", site::SITE_URL, family.slug);
    let title = format!("หมวดเหยื่อ: {}", family.label);
    let page = render(template, &title, family.blurb, &url, "website", None);
    write_page(&format!("lure/{}", family.slug), &page);
  }
}

fn write_page(relative: &str, page: &str) {
  let dir = Path::new("dist").join(relative);
  fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("cannot create {}: {e}", dir.display()));
  let path = dir.join("index.html");
  fs::write(&path, page).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
  println!("post_build: wrote {}", path.display());
}

fn render(
  template: &str,
  title: &str,
  description: &str,
  url: &str,
  og_type: &str,
  image: Option<&str>,
) -> String {
  let mut out = set_title(template, title);
  out = set_meta(&out, "name", "description", description);
  out = set_meta(&out, "property", "og:title", title);
  out = set_meta(&out, "property", "og:description", description);
  out = set_meta(&out, "property", "og:type", og_type);
  out = set_meta(&out, "property", "og:url", url);
  out = set_meta(&out, "name", "twitter:title", title);
  out = set_meta(&out, "name", "twitter:description", description);
  if let Some(image) = image {
    out = set_meta(&out, "property", "og:image", image);
    out = set_meta(&out, "name", "twitter:image", image);
  }
  out
}

/// Replace the contents of `<title>...</title>`.
fn set_title(html: &str, title: &str) -> String {
  let start = html.find("<title>").expect("template has a <title> tag");
  let end = html[start..]
    .find("</title>")
    .expect("template closes </title>")
    + start;
  let mut out = String::with_capacity(html.len() + 64);
  out.push_str(&html[..start]);
  out.push_str("<title>");
  out.push_str(&xml::escape(title));
  out.push_str(" · ");
  out.push_str(site::TITLE);
  out.push_str(&html[end..]);
  out
}

/// Replace the `content="..."` value of a `<meta {kind}="{name}" .../>` tag.
fn set_meta(html: &str, kind: &str, name: &str, content: &str) -> String {
  let needle = format!("{kind}=\"{name}\"");
  let mut out = String::with_capacity(html.len() + 64);
  let mut rest = html;
  while let Some(idx) = rest.find(&needle) {
    let tag_start = rest[..idx]
      .rfind("<meta")
      .expect("meta tag before attribute");
    let tag_end = idx
      + rest[idx..]
        .find('>')
        .expect("meta tag closes after attribute");
    out.push_str(&rest[..tag_start]);
    let tag = &rest[tag_start..=tag_end];
    let cpos = tag
      .find("content=\"")
      .expect("meta tag has a content attribute");
    let value_start = cpos + "content=\"".len();
    let value_end = tag[value_start..].find('"').expect("content value closes") + value_start;
    let mut new_tag = String::with_capacity(tag.len() + 64);
    new_tag.push_str(&tag[..value_start]);
    new_tag.push_str(&xml::escape(content));
    new_tag.push_str(&tag[value_end..]);
    out.push_str(&new_tag);
    rest = &rest[tag_end + 1..];
  }
  out.push_str(rest);
  out
}
