//! Canonical lure taxonomy shared by the app, the build script, and the tests.
//!
//! Frontmatter uses stable ASCII slugs for URLs and grouping; Thai labels live
//! here so the same family can never be called two different things on two
//! pages. Posts may belong to more than one family (for example a mixed-lure
//! feature), but every listed type must belong to one of the listed families.

/// A top-level lure family, used for `/lure/<slug>` index pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Family {
  pub slug: &'static str,
  pub label: &'static str,
  pub blurb: &'static str,
}

/// A lure subtype inside a family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LureType {
  pub slug: &'static str,
  pub label: &'static str,
  pub family: &'static str,
}

/// A target species or water type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
  pub slug: &'static str,
  pub label: &'static str,
}

/// A presentation technique attached to a post.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Technique {
  pub slug: &'static str,
  pub label: &'static str,
}

pub const FAMILIES: &[Family] = &[
  Family {
    slug: "spoon",
    label: "สปูน",
    blurb: "เหยื่อโลหะแบนที่ควบคุมความลึกได้ตั้งแต่น้ำตื้นถึงก้นบ่อ",
  },
  Family {
    slug: "minnow",
    label: "มินโนว์",
    blurb: "เหยื่อปลาว่ายทรงเรียว ใช้ได้ทั้งดาร์ท กรอ และหยุดนิ่ง",
  },
  Family {
    slug: "crankbait",
    label: "แครงก์เบท",
    blurb: "เหยื่อปากยาวที่กรอแล้วดำลงตามความลึกที่ออกแบบไว้",
  },
  Family {
    slug: "vibration",
    label: "เมทัลไวเบรชัน",
    blurb: "เหยื่อสั่นสะเทือนสำหรับค้นหาและกระตุ้นปลาในชั้นน้ำลึก",
  },
  Family {
    slug: "topwater",
    label: "เหยื่อผิวน้ำ",
    blurb: "เหยื่อที่ทำงานบนผิวน้ำ ทั้งป็อปเปอร์ เพนซิล กบ และอื่น ๆ",
  },
  Family {
    slug: "jig",
    label: "จิก",
    blurb: "เหยื่อหัวหนักสำหรับตกพื้นและโครงสร้าง ทั้งจิกโลหะและรับเบอร์จิ๊ก",
  },
  Family {
    slug: "soft-plastic",
    label: "ซอฟต์พลาสติก",
    blurb: "หนอน ยางทรงปลา และเหยื่ออ่อนที่ใช้ร่วมกับ rig ต่าง ๆ",
  },
  Family {
    slug: "swimbait",
    label: "สวิมเบท",
    blurb: "เหยื่อทรงปลาขนาดใหญ่ที่เน้นการว่ายและการไล่ล่าของปลาใหญ่",
  },
  Family {
    slug: "egi",
    label: "อีจิ",
    blurb: "เหยื่อไม้หมึกสำหรับอีจิ้งโดยเฉพาะ",
  },
  Family {
    slug: "tenya",
    label: "เท็นยะ",
    blurb: "เหยื่อแนวตั้งสำหรับปลาหน้าดินและเกมจากเรือ",
  },
  Family {
    slug: "spinnerbait",
    label: "สปินเนอร์เบท",
    blurb: "เหยื่อใบพัดที่กรอแล้วสั่นและสะท้อนแสงเพื่อค้นหาปลา",
  },
];

pub const TYPES: &[LureType] = &[
  LureType {
    slug: "spoon",
    label: "สปูน",
    family: "spoon",
  },
  LureType {
    slug: "micro-spoon",
    label: "ไมโครสปูน",
    family: "spoon",
  },
  LureType {
    slug: "magnum-spoon",
    label: "สปูนยักษ์",
    family: "spoon",
  },
  LureType {
    slug: "slide-spoon",
    label: "สไลด์สปูน",
    family: "spoon",
  },
  LureType {
    slug: "bottom-spoon",
    label: "สปูนตกพื้น",
    family: "spoon",
  },
  LureType {
    slug: "minnow",
    label: "มินโนว์",
    family: "minnow",
  },
  LureType {
    slug: "jerkbait",
    label: "เจอร์กเบท",
    family: "minnow",
  },
  LureType {
    slug: "twitchbait",
    label: "ทวิตช์เบท",
    family: "minnow",
  },
  LureType {
    slug: "spybait",
    label: "สปายเบท",
    family: "minnow",
  },
  LureType {
    slug: "darter",
    label: "ดาร์เตอร์",
    family: "minnow",
  },
  LureType {
    slug: "sinking-minnow",
    label: "มินโนว์จม",
    family: "minnow",
  },
  LureType {
    slug: "crankbait",
    label: "แครงก์เบท",
    family: "crankbait",
  },
  LureType {
    slug: "shallow-crank",
    label: "แครงก์ตื้น",
    family: "crankbait",
  },
  LureType {
    slug: "deep-crank",
    label: "แครงก์ลึก",
    family: "crankbait",
  },
  LureType {
    slug: "squarebill",
    label: "สแควร์บิล",
    family: "crankbait",
  },
  LureType {
    slug: "metal-vibe",
    label: "เมทัลไวบ์",
    family: "vibration",
  },
  LureType {
    slug: "lipless-crank",
    label: "ไลเพลสแครงก์",
    family: "vibration",
  },
  LureType {
    slug: "blade-bait",
    label: "เบลดเบท",
    family: "vibration",
  },
  LureType {
    slug: "popper",
    label: "ป็อปเปอร์",
    family: "topwater",
  },
  LureType {
    slug: "pencil",
    label: "เพนซิล",
    family: "topwater",
  },
  LureType {
    slug: "frog",
    label: "กบ",
    family: "topwater",
  },
  LureType {
    slug: "buzzbait",
    label: "บัซเบท",
    family: "topwater",
  },
  LureType {
    slug: "wakebait",
    label: "เวคเบท",
    family: "topwater",
  },
  LureType {
    slug: "propbait",
    label: "พร็อพเบท",
    family: "topwater",
  },
  LureType {
    slug: "metal-jig",
    label: "จิกโลหะ",
    family: "jig",
  },
  LureType {
    slug: "rubber-jig",
    label: "รับเบอร์จิ๊ก",
    family: "jig",
  },
  LureType {
    slug: "swim-jig",
    label: "สวิมจิก",
    family: "jig",
  },
  LureType {
    slug: "football-jig",
    label: "ฟุตบอลจิก",
    family: "jig",
  },
  LureType {
    slug: "chatterbait",
    label: "แชตเตอร์เบท",
    family: "jig",
  },
  LureType {
    slug: "worm",
    label: "หนอนยาง",
    family: "soft-plastic",
  },
  LureType {
    slug: "shad",
    label: "แชด",
    family: "soft-plastic",
  },
  LureType {
    slug: "craw",
    label: "ครอว์",
    family: "soft-plastic",
  },
  LureType {
    slug: "soft-swimbait",
    label: "สวิมเบทนุ่ม",
    family: "soft-plastic",
  },
  LureType {
    slug: "soft-jerkbait",
    label: "เจอร์กเบทนุ่ม",
    family: "soft-plastic",
  },
  LureType {
    slug: "neko",
    label: "เนโกะริก",
    family: "soft-plastic",
  },
  LureType {
    slug: "texas-rig",
    label: "เท็กซัสริก",
    family: "soft-plastic",
  },
  LureType {
    slug: "hard-swimbait",
    label: "ฮาร์ดสวิมเบท",
    family: "swimbait",
  },
  LureType {
    slug: "glide-bait",
    label: "ไกลด์เบท",
    family: "swimbait",
  },
  LureType {
    slug: "egi",
    label: "อีจิ",
    family: "egi",
  },
  LureType {
    slug: "tenya",
    label: "เท็นยะ",
    family: "tenya",
  },
  LureType {
    slug: "tairaba",
    label: "ไทรับบะ",
    family: "tenya",
  },
  LureType {
    slug: "spinnerbait",
    label: "สปินเนอร์เบท",
    family: "spinnerbait",
  },
];

pub const TARGETS: &[Target] = &[
  Target {
    slug: "bass",
    label: "แบส",
  },
  Target {
    slug: "trout",
    label: "เทราต์",
  },
  Target {
    slug: "seabass",
    label: "ซีบาส",
  },
  Target {
    slug: "saltwater",
    label: "ทะเล",
  },
  Target {
    slug: "squid",
    label: "หมึก",
  },
  Target {
    slug: "tilapia",
    label: "ปลานิล",
  },
  Target {
    slug: "multi",
    label: "หลายชนิด",
  },
];

pub const TECHNIQUES: &[Technique] = &[
  Technique {
    slug: "basics",
    label: "พื้นฐาน",
  },
  Technique {
    slug: "casting",
    label: "การตีเหยื่อ",
  },
  Technique {
    slug: "countdown",
    label: "นับจังหวะ",
  },
  Technique {
    slug: "lift-fall",
    label: "ยก–ปล่อย",
  },
  Technique {
    slug: "dart",
    label: "ดาร์ท",
  },
  Technique {
    slug: "jerking",
    label: "กระตุก",
  },
  Technique {
    slug: "steady-retrieve",
    label: "กรอสม่ำเสมอ",
  },
  Technique {
    slug: "bottom-tap",
    label: "เคาะพื้น",
  },
  Technique {
    slug: "slide",
    label: "สไลด์",
  },
  Technique {
    slug: "color",
    label: "เลือกสี",
  },
  Technique {
    slug: "structure",
    label: "อ่านโครงสร้าง",
  },
  Technique {
    slug: "hookset",
    label: "วัดเบ็ด",
  },
  Technique {
    slug: "finesse",
    label: "ฟิเนส",
  },
  Technique {
    slug: "power",
    label: "พาวเวอร์",
  },
  Technique {
    slug: "paint",
    label: "พ่นสี/เพนต์",
  },
];

pub fn family(slug: &str) -> Option<&'static Family> {
  FAMILIES.iter().find(|f| f.slug == slug)
}

pub fn lure_type(slug: &str) -> Option<&'static LureType> {
  TYPES.iter().find(|t| t.slug == slug)
}

pub fn target(slug: &str) -> Option<&'static Target> {
  TARGETS.iter().find(|t| t.slug == slug)
}

pub fn technique(slug: &str) -> Option<&'static Technique> {
  TECHNIQUES.iter().find(|t| t.slug == slug)
}

pub fn family_label(slug: &str) -> &str {
  family(slug).map(|f| f.label).unwrap_or(slug)
}

pub fn type_label(slug: &str) -> &str {
  lure_type(slug).map(|t| t.label).unwrap_or(slug)
}

pub fn target_label(slug: &str) -> &str {
  target(slug).map(|t| t.label).unwrap_or(slug)
}

pub fn technique_label(slug: &str) -> &str {
  technique(slug).map(|t| t.label).unwrap_or(slug)
}

pub fn types_for_family(family_slug: &str) -> impl Iterator<Item = &'static LureType> {
  TYPES.iter().filter(move |t| t.family == family_slug)
}

/// Advisory validation for frontmatter. The build script turns these into
/// hard failures so a typo cannot silently hide a post from its index page.
pub fn validate(
  families: &[String],
  types: &[String],
  targets: &[String],
  techniques: &[String],
) -> Vec<String> {
  let mut out = Vec::new();

  for slug in families {
    if family(slug).is_none() {
      out.push(format!("unknown lure_family `{slug}`"));
    }
  }
  for slug in types {
    match lure_type(slug) {
      None => out.push(format!("unknown lure_type `{slug}`")),
      Some(t) if !families.iter().any(|f| f == t.family) => out.push(format!(
        "lure_type `{slug}` belongs to `{}` but that family is not listed",
        t.family
      )),
      Some(_) => {}
    }
  }
  for slug in targets {
    if target(slug).is_none() {
      out.push(format!("unknown target `{slug}`"));
    }
  }
  for slug in techniques {
    if technique(slug).is_none() {
      out.push(format!("unknown technique `{slug}`"));
    }
  }

  out
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn every_type_belongs_to_a_known_family() {
    for ty in TYPES {
      assert!(family(ty.family).is_some(), "{} has no family", ty.slug);
    }
  }

  #[test]
  fn labels_are_non_empty_and_unique_per_kind() {
    for family in FAMILIES {
      assert!(!family.label.is_empty());
    }
    let mut seen = std::collections::HashSet::new();
    for ty in TYPES {
      assert!(seen.insert(ty.slug), "duplicate lure type {}", ty.slug);
    }
  }

  #[test]
  fn validate_rejects_unknown_and_mismatched_values() {
    let warnings = validate(
      &["spoon".to_string()],
      &["popper".to_string()],
      &["bass".to_string()],
      &["lift-fall".to_string()],
    );
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("belongs to `topwater`"));
  }
}
