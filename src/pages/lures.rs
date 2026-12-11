use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;

use fishing_notes::content::Post;
use fishing_notes::taxonomy;

use crate::components::PostCard;
use crate::pages::not_found::NotFound;

/// Landing page for the structured lure taxonomy.
#[component]
pub fn Lures() -> impl IntoView {
  let posts = expect_context::<Vec<Post>>();
  let cards = taxonomy::FAMILIES
    .iter()
    .map(|family| {
      let count = posts
        .iter()
        .filter(|p| p.meta.lure_family.iter().any(|f| f == family.slug))
        .count();
      let types = taxonomy::types_for_family(family.slug)
        .filter(|ty| {
          posts
            .iter()
            .any(|p| p.meta.lure_type.iter().any(|t| t == ty.slug))
        })
        .map(|ty| ty.label)
        .collect::<Vec<_>>();
      (family, count, types)
    })
    .collect::<Vec<_>>();

  view! {
      <Title text="หมวดเหยื่อ · Fishing Notes"/>
      <section class="container lures-page">
          <header class="lures-head">
              <p class="eyebrow">"LURE INDEX"</p>
              <h1 class="section-title">"เลือกอ่านตามประเภทเหยื่อ"</h1>
              <p class="section-sub">
                  "จัดกลุ่มบทความตามชนิดเหยื่อ ไม่ใช่ตามรุ่นสินค้า — เลือกหมวดที่สนใจแล้วไล่อ่านเทคนิคที่เกี่ยวข้อง"
              </p>
          </header>

          <div class="lures-grid">
              {cards
                  .into_iter()
                  .map(|(family, count, types)| {
                      let href = crate::util::href(&format!("/lure/{}", family.slug));
                      let type_line = if types.is_empty() {
                          "ยังไม่มีบทความในหมวดนี้".to_string()
                      } else {
                          types.join(" · ")
                      };
                      view! {
                          <A href=href>
                              <article class="family-card">
                                  <div class="family-card-head">
                                      <span class="family-label">{family.label}</span>
                                      <span class="tag-count">{count}</span>
                                  </div>
                                  <p class="family-blurb">{family.blurb}</p>
                                  <p class="family-types">{type_line}</p>
                              </article>
                          </A>
                      }
                  })
                  .collect::<Vec<_>>()}
          </div>
      </section>
  }
}

/// One family page, e.g. `/lure/spoon`.
#[component]
pub fn LureFamily() -> impl IntoView {
  let params = use_params_map();
  let posts = expect_context::<Vec<Post>>();

  let data = Memo::new(move |_| {
    let slug = params.get().get("family").unwrap_or_default();
    taxonomy::family(&slug).map(|family| {
      let all = posts
        .iter()
        .filter(|p| p.meta.lure_family.iter().any(|f| f == family.slug))
        .cloned()
        .collect::<Vec<_>>();
      let sections = taxonomy::types_for_family(family.slug)
        .filter_map(|ty| {
          let typed = all
            .iter()
            .filter(|p| p.meta.lure_type.iter().any(|t| t == ty.slug))
            .cloned()
            .collect::<Vec<_>>();
          (!typed.is_empty()).then_some((ty, typed))
        })
        .collect::<Vec<_>>();
      let covered = sections
        .iter()
        .flat_map(|(_, typed)| typed.iter().map(|p| p.slug.as_str()))
        .collect::<std::collections::HashSet<_>>();
      let untyped = all
        .iter()
        .filter(|p| !covered.contains(p.slug.as_str()))
        .cloned()
        .collect::<Vec<_>>();
      (family, all.len(), sections, untyped)
    })
  });

  view! {
      <Show when=move || data.get().is_some() fallback=|| view! { <NotFound/> }>
          {move || {
              data.get()
                  .map(|(family, count, sections, untyped)| {
                      let title = format!("หมวดเหยื่อ: {}", family.label);
                      let back = crate::util::href("/lures");
                      let family_types = taxonomy::types_for_family(family.slug)
                          .filter(|ty| {
                              sections
                                  .iter()
                                  .any(|(section_type, _)| section_type.slug == ty.slug)
                          })
                          .map(|ty| ty.label)
                          .collect::<Vec<_>>();
                      view! {
                          <Title text=format!("{title} · Fishing Notes")/>
                          <section class="container lure-family-page">
                              <div class="lure-family-top">
                                  <A href=back>
                                      <span class="back-link">"← หมวดเหยื่อทั้งหมด"</span>
                                  </A>
                                  <span class="article-top-meta">"LURE FAMILY"</span>
                              </div>
                              <header class="lure-family-head">
                                  <p class="eyebrow">"LURE FAMILY"</p>
                                  <h1 class="section-title">{family.label}</h1>
                                  <p class="section-sub">{family.blurb}</p>
                                  <p class="lure-family-meta">
                                      {format!("{count} บทความ")}
                                      {(!family_types.is_empty()).then(|| {
                                          format!(" · {}", family_types.join(" · "))
                                      })}
                                  </p>
                              </header>

                              {(!sections.is_empty()).then(|| {
                                  view! {
                                      <div class="lure-type-sections">
                                          {sections
                                              .into_iter()
                                              .map(|(ty, typed)| {
                                                  view! {
                                                      <section class="type-section">
                                                          <header class="type-head">
                                                              <h2 class="type-title">{ty.label}</h2>
                                                              <span class="type-count">{typed.len()}</span>
                                                          </header>
                                                          <div class="story-grid">
                                                              {typed
                                                                  .into_iter()
                                                                  .map(|post| view! { <PostCard post=post/> })
                                                                  .collect::<Vec<_>>()}
                                                          </div>
                                                      </section>
                                                  }
                                              })
                                              .collect::<Vec<_>>()}
                                      </div>
                                  }
                              })}

                              {(!untyped.is_empty()).then(|| {
                                  view! {
                                      <section class="type-section">
                                          <header class="type-head">
                                              <h2 class="type-title">"อื่น ๆ"</h2>
                                              <span class="type-count">{untyped.len()}</span>
                                          </header>
                                          <div class="story-grid">
                                              {untyped
                                                  .into_iter()
                                                  .map(|post| view! { <PostCard post=post/> })
                                                  .collect::<Vec<_>>()}
                                          </div>
                                      </section>
                                  }
                              })}

                              {(count == 0).then(|| {
                                  view! {
                                      <div class="empty-state">
                                          <p class="empty-title">"ยังไม่มีบทความในหมวดนี้"</p>
                                          <p class="empty-sub">
                                              "หมวดนี้ถูกเตรียมไว้ใน taxonomy แล้ว — เพิ่มบทความเมื่อพร้อม"
                                          </p>
                                      </div>
                                  }
                              })}
                          </section>
                      }
                  })
          }}
      </Show>
  }
}
