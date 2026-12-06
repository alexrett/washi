---
title: Make slides from Markdown in Washi
description: Play any Washi note as a slideshow: slide breaks, layouts, themes, pictures, columns and speaker notes in Marp syntax, and export the slides to PDF.
nav: Slides
h1: Slides
lead: Any note can be played as a slideshow. Write it in Markdown, press a key, and present.
---

## Play a note as slides {#play-a-note-as-slides}

View → Play Slideshow (<kbd>cmd-alt-p</kbd>). During the show:

| Keys | Action |
|---|---|
| <kbd>right</kbd> or <kbd>space</kbd> | Next slide |
| <kbd>left</kbd> | Previous slide |
| <kbd>n</kbd> | Show or hide speaker notes |
| <kbd>escape</kbd> | End the show |

File → Export → Slides (PDF) saves the deck as a PDF, one slide per page.

## Where slides start {#where-slides-start}

- `---` on its own line starts a new slide.
- A note without any `---` gets one slide per `#` and `##` heading, so an ordinary note plays as slides as it is.
- Text that doesn't fit on a slide is scaled down.

```markdown
# Q4 review

Sales and plans

---

## What went well

- Two new markets
- Churn down to 2%
```

## Start from a template {#start-from-a-template}

- File → **New Presentation** opens a deck that shows every layout. Change the text and keep what you need.
- Format → **Slide** inserts one layout at the caret: Title Slide, Bullet Points, Two Columns, Picture on the Left, Picture on the Right, Section Break or Speaker Note.
- The [assistant](/docs/assistant/)'s **To Slides** action turns a note or a selection into a deck.

## Directives {#directives}

Slides use the syntax of [Marp](https://marp.app). Settings for the whole deck go in the front matter at the top of the note:

```markdown
---
theme: gaia
paginate: true
footer: Q4 review
---
```

| Directive | Values | What it does |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | The look of the deck |
| `paginate` | `true`, `false` | Slide numbers |
| `size` | `16:9`, `4:3` | The shape of the slides |
| `header`, `footer` | any text | Text on every slide |
| `headingDivider` | `1` to `6` | Start a slide at every heading of this level or higher |
| `backgroundColor`, `color` | a CSS color | Colors of the slides and the text |
| `class` | `lead`, `invert`, `columns` | A layout for the slides |

## Layouts {#layouts}

A class changes one slide's layout. Put it in an HTML comment on the slide:

```markdown
<!-- _class: lead -->
# Thank you!
```

- `lead` centers the slide: good for titles and section breaks.
- `invert` swaps light and dark.
- `columns` puts each subheading or block in its own column.

`<!-- _class: … -->` with an underscore applies to this slide only. `<!-- class: … -->` without it applies to this slide and every slide after it.

## Pictures {#pictures}

| You write | You get |
|---|---|
| `![bg](photo.jpg)` | The picture fills the slide behind the text |
| `![bg contain](photo.jpg)` | The whole picture fits on the slide |
| `![bg left:40%](photo.jpg)` | The picture fills the left 40%, the text sits on the right |
| `![bg right](photo.jpg)` | The picture on the right half |
| `![bg vertical](a.jpg)` | Several backgrounds stacked from top to bottom instead of side by side |
| `![w:300](chart.png)` | The picture 300 pixels wide |

## Speaker notes {#speaker-notes}

Any other HTML comment is a speaker note. It isn't shown on the slide; press <kbd>n</kbd> during the show to read it.

```markdown
## Pricing

- Free on every platform

<!-- Remind them it's open source. -->
```

## Defaults for every deck {#defaults-for-every-deck}

Settings → Slides sets the theme, dark slides, the size, the font, slide numbers, the header and the footer for decks that don't set their own. `{title}` in the header or footer is replaced by the note's name. See [Settings](/docs/settings/#slides).
