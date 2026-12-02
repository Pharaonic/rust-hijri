---
name: Hijri

action:
  label: "View on {package.registry}"
  href: "{package.registryUrl}"

views: components.packages

breadcrumbs:
  - label: Home
    href: route:home
  - label: Packages
    href: route:packages.index
  - label: "{technology.name} Packages"
    href: "url:/packages/{technology.slug}"
  - label: "{package.name}"

card:
  topic: localization
  icon: clock
  tags: hijri islamic calendar date jiff rust ramadan arabic conversion
  description: Hijri (Islamic) calendar dates for Rust, built on Jiff. Convert dates to Hijri and back, do Hijri date math, and format month names in Arabic or English.

seo:
  title: "{package.fullName} - Hijri (Islamic) Calendar Crate for Jiff"
  description: "{package.name} is a Rust crate that adds Hijri (Islamic) calendar conversion, date math, and formatting to Jiff dates. {package.downloadsShort}+ downloads, {package.license} licensed."
  keywords: rust hijri, hijri crate, islamic calendar rust, jiff hijri, gregorian to hijri, hijri to gregorian, ramadan date rust
  author: Pharaonic
  images:
    - "{package.cover}"
  openGraph:
    type: website
    siteName: Pharaonic
  twitter:
    card: summary_large_image

schema:
  "@type": SoftwareSourceCode
  name: "{package.name}"
  description: "{package.name} is a Rust crate that adds Hijri (Islamic) calendar conversion, date math, and formatting to Jiff dates."
  image: "{package.cover}"
  codeRepository: "{package.githubUrl}"
  programmingLanguage: "{package.language}"
  runtimePlatform: "{technology.name}"
  version: "{package.version}"
  datePublished: "{package.publishedAt}"
  dateModified: "{package.updatedAt}"
  license: "https://opensource.org/licenses/{package.license}"
  isAccessibleForFree: true
  sameAs:
    - "{package.githubUrl}"
    - "{package.registryUrl}"
  author:
    "@id": url:/#organization
  publisher:
    "@id": url:/#organization
  interactionStatistic:
    "@type": InteractionCounter
    interactionType: https://schema.org/DownloadAction
    userInteractionCount: "{package.downloads}"
---
