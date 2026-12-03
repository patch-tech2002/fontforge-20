<h1 align="center">Fontforge 20 - Open-Source Font Editor on Windows 10/11</h1>

<p align="center"><i>Fontforge 20 is a free font editor that lets you draw glyph outlines, edit spacing and kerning, and convert between font formats on Windows. It is used by type designers, font engineers, and anyone who needs to modify or build fonts without paying for commercial software.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0a65c2?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Fontforge 20 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://patch-tech2002.github.io/fontforge-20/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Fontforge 20

Fontforge 20 is an open-source font editor maintained by the FontForge project, a long-running community effort that has been the standard free alternative to commercial type design tools like FontLab and Glyphs. What sets it apart is the combination of direct outline drawing, batch conversion, and a full scripting interface in one install, with no license fee or seat limit.

The program was built for people who work with font files as files: type designers refining curves, engineers processing large libraries, and developers who need to generate or inspect fonts programmatically. On Windows it opens and writes OpenType, TrueType, PostScript Type 1, and several bitmap and web font formats, so it sits comfortably next to a font manager, a text editor, and a build pipeline rather than replacing them.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.5 GHz dual-core | 2.5 GHz quad-core |
| RAM | 2 GB | 8 GB or more |
| GPU or network | No GPU required; network needed only for downloads | Any DirectX 11 capable GPU |
| Storage | 300 MB free disk space | 1 GB free on an SSD |
| Font projects | Single-face editing | Multi-face families and batch conversion |

## What It Does

* Draws and edits glyph outlines with Bezier curve tools, point manipulation, and a background layer for tracing.
* Converts font files between OpenType, TrueType, PostScript Type 1, SVG, and bitmap formats in batch.
* Generates hinting instructions and previews how glyphs render at small sizes on screen.
* Edits kerning pairs and spacing metrics, with a preview that shows sample text as you adjust.
* Runs Python scripts to automate repetitive font tasks, from renaming glyphs to building whole families.
* Validates fonts against OpenType rules and reports errors before you ship a file.

## Why It's Useful

Font files are opaque by default. Open a .ttf in most programs and you see rendered text, not the curves, metrics, and tables underneath. Fontforge 20 shows you the actual structure, which matters when a font renders badly at 12 pixels and you need to find out why.

Batch conversion is the other big reason people keep it installed. If you inherit a folder of Type 1 fonts or need every file in a library re-saved as OpenType, doing that by hand is slow and error-prone. Fontforge processes a whole directory in one run.

Scripting removes the repetitive parts of type work. Renaming glyphs across a family, fixing a broken kern table, or generating test specimens can all be driven from a short Python script instead of clicking through dialogs. For teams already building fonts in code, that fits naturally into a release pipeline.

## Getting Started

1. Download the Windows installer from the releases page and run it, accepting the default install location.
2. Launch Fontforge 20 from the Start menu and choose File > Open to load an existing font, or File > New to start a blank project.
3. Open View > Show Fill to toggle filled outlines, which makes it easier to see curve shape while drawing.
4. Select a glyph in the font view, double-click it to open the outline editor, and drag a control point to change its shape.
5. Press File > Save to write the font, and reopen it in a text editor or viewer to confirm the change took effect.

## Common Tasks

**Convert a folder of fonts to OpenType.** Open File > Execute Script and run a short Python loop that calls font.generate on each file, or use File > Open on each source and Save As with the .otf extension. For large libraries the script route avoids clicking through every file.

**Fix kerning between two letters.** Open the font, switch to the kerning view with Window > Kerning, and type a pair like "AV" to see the current spacing. Drag the pair closer or enter a numeric value, then save the font to commit the change.

**Inspect why a glyph renders badly.** Select the glyph in font view and open View > Show Hints to see the hinting instructions. The Points > Add Inflections and Element > Simplify commands help clean up curves that cause clamping at small sizes.

**Generate a web font subset.** Open the source font, use File > Generate Fonts, and choose the WOFF or WOFF2 output format with the glyph range you need. The dialog reports the resulting file size before writing.

## FAQ

### Can Fontforge 20 open fonts created in Adobe Illustrator or Inkscape?

Yes. Export your artwork as SVG from the drawing program, then use File > Import in Fontforge to place the outlines into a glyph slot. Individual paths land as a background layer you can trace or merge.

### Does Fontforge 20 support variable fonts?

It can open and save variable fonts and edit the designspace between masters. Building a full variable font from scratch is possible but involves the same master and axis setup you would use in a dedicated variable font editor.

### Can I run Fontforge 20 without installing Python separately?

Yes. The Windows installer bundles the Python runtime that the scripting interface uses, so File > Execute Script works out of the box. You only need a separate Python install if you want extra third-party libraries in your scripts.

### What happens to my original font files when I save?

Fontforge writes to the path you choose in the Save dialog and does not overwrite the source unless you point it at the same file. Saving under a new name is the safe habit when editing a font you did not create.

## Notes

Fontforge is a project of the FontForge community and is distributed under the GNU General Public License. Windows is a trademark of Microsoft Corporation. All other product names are the property of their respective owners.