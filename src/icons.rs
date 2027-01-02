use leptos::prelude::*;

/// Fishing Notes master mark: a faceted rose ribbon drawn from four polygons.
#[component]
pub fn BrandMark() -> impl IntoView {
  view! {
      <svg
          xmlns="http://www.w3.org/2000/svg"
          viewBox="32 62 170 144"
          width="1.18em"
          height="1em"
          aria-hidden="true"
      >
          <polygon points="132,120 198,66 198,98 152,136" fill="#be123c" />
          <polygon points="36,120 112,172 198,104 198,136 112,202 36,148" fill="#f43f5e" />
          <polygon points="36,120 112,66 198,136 198,168 112,96 36,148" fill="#fb7185" />
          <polygon points="36,120 68,98 68,126 36,148" fill="#ffe4e6" />
      </svg>
  }
}

#[component]
pub fn ArrowIcon() -> impl IntoView {
  view! {
      <svg
          viewBox="0 0 24 24"
          width="1em"
          height="1em"
          fill="none"
          stroke="currentColor"
          stroke-width="1.7"
          stroke-linecap="round"
          stroke-linejoin="round"
          aria-hidden="true"
      >
          <path d="M4 12h15"/>
          <path d="m13 6 6 6-6 6"/>
      </svg>
  }
}

#[component]
pub fn SearchIcon() -> impl IntoView {
  view! {
      <svg viewBox="0 0 24 24" width="1em" height="1em" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <circle cx="11" cy="11" r="8"/>
          <line x1="21" y1="21" x2="16.65" y2="16.65"/>
      </svg>
  }
}

#[component]
pub fn SunIcon() -> impl IntoView {
  view! {
      <svg viewBox="0 0 24 24" width="1em" height="1em" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <circle cx="12" cy="12" r="5"/>
          <line x1="12" y1="1" x2="12" y2="3"/>
          <line x1="12" y1="21" x2="12" y2="23"/>
          <line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/>
          <line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/>
          <line x1="1" y1="12" x2="3" y2="12"/>
          <line x1="21" y1="12" x2="23" y2="12"/>
          <line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/>
          <line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/>
      </svg>
  }
}

#[component]
pub fn MoonIcon() -> impl IntoView {
  view! {
      <svg viewBox="0 0 24 24" width="1em" height="1em" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/>
      </svg>
  }
}

#[component]
pub fn HeartIcon() -> impl IntoView {
  view! {
      <svg viewBox="0 0 24 24" width="1em" height="1em" fill="currentColor" stroke="none" aria-hidden="true">
          <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/>
      </svg>
  }
}
