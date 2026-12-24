# Design: an answer in clay

Apply this design to the interface I describe next. If I have not described one yet, ask me what to build. Keep the existing behaviour and texts of the project; change only the presentation. Source: https://d9911.github.io/telegram-my-id/

## Idea

The first screen is one flat field of colour with two objects made of clay: a giant short answer on the left and the tool itself on the right. The tool sits inside the badge of the project, opened up to full size: a teal frame, a cream sheet, a lavender clip, a pink button. Every command has its own field colour, and the whole screen changes with it.

## Colours

| Name | Value | Use |
| --- | --- | --- |
| cream | `#fffaf0` | page and sheet |
| card | `#f5f0e0` | quiet buttons, code |
| teal | `#1a3a3a` | frame, giant answer, selected command |
| lavender | `#b8a4ed` | clip, hover |
| pink | `#ff4d8b` | the button on the clip, field of a choice |
| peach, mint, ochre | `#ffb084` `#a4d4c5` `#e8b94a` | fields of the other commands |
| ink | `#0a0a0a` | text, main button |

Text on a field is always ink. A field is never a gradient.

## Typography

- Rubik for everything: 800 for the giant answer, 700 and 600 for titles, 400 and 500 for text. SIL OFL, hosted with the project. Korean, Japanese and Chinese use system fonts.
- Commands and code use the system monospaced font, because they are typed.
- Giant answer: fitted to the width of its column, at most 260px, tracking -0.03em, line height 0.84. A long number stands in rows of three digits.
- Title `clamp(1.75rem, 2.9vw, 2.6rem)`, section title `clamp(1.9rem, 3.6vw, 3rem)`, body 1rem, replies 0.97rem. Sentence case.

## Relief

- Giant answer: an SVG filter with a soft specular light from the upper left and one short shadow below.
- Frame, clip and button: an inner highlight on the top edge, an inner shade on the bottom edge, one shadow under the object.
- Only these objects have relief. Bubbles, fields and buttons of the tool are flat.

## Layout

- Up to 1376px. Left column 1.15 parts: title, two lines of text, the answer at the bottom. Right column 1 part: the clipboard, at most 544px wide.
- Under the field: numbered steps on the left, a screenshot on the right. Steps have numbers because their order matters.
- Up to 860px: one column, the answer at most 250px high, commands in one scrolling row.
- Footer: links in a row, then years on the left, the project icon in the centre, the author on the right.

## Motion

- A new answer is pressed into place for 0.38s, row by row. The field changes its colour for 0.45s. Nothing moves by itself, and reduced motion stops both.

## Accessibility

- Text contrast of at least 4.5:1, targets of 44px, visible focus, a name for every button.
- The giant answer is hidden from assistive technology, because the same text is in the chat. The chat is a log, so new replies are announced.
