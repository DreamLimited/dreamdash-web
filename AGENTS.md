# Agent instructions

## Boundaries

- `dreamdash.org`: public product marketing, documentation entry points, pricing, and conversion.
- `app.dreamdash.org`: authenticated SaaS application; source is `DreamLimited/dreamdash-app`.
- `api.dreamdash.org`: programmatic API.
- `dreamlimited.net`: United Dream Limited corporate HQ; do not duplicate corporate content here.

## Technical constraints

- Keep this site static and GitHub Pages-compatible.
- Preserve `CNAME` with `dreamdash.org` and preserve `.nojekyll`.
- Do not add authentication or product backend code to this repository.
- Optimize images and scripts before adding dependencies.
- Fonts are self-hosted (`assets/fonts/`, declared at the top of `assets/css/style.css`); do not reintroduce a Google Fonts `@import`.
- `assets/fonts/boxicons.woff2` is a subset of the glyphs the pages use. After adding an icon to a page, run `rustc --edition=2024 -O scripts/subset-boxicons.rs -o /tmp/subset-boxicons && /tmp/subset-boxicons` from the site root (Rust 1.88+, `libharfbuzz-bin` and `woff2`); it subsets from `boxicons.ttf`.
- Maintain WCAG 2.2 AA keyboard, contrast, and semantic HTML standards where practical.

## Content rules

- Describe shipped capabilities accurately; label planned functionality.
- Do not invent customers, testimonials, certifications, performance figures, or prices.
- Direct application calls to action to `https://app.dreamdash.org`.
- Preserve the licensed-template record in `README.md`.
