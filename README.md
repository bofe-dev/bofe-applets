<h1 align="center"><img height="36" src="https://about.bofe.app/icon.svg"/>&nbsp;<b>Bofe Applets</b></h1>

<p align="center">Free and open-source cloud storage platform designed for privacy and user control.</p>

<p align="center">
  <a href="https://github.com/bofe-dev/bofe-applets/blob/main/LICENSE">
    <img
      src="https://img.shields.io/github/license/bofe-dev/bofe-applets?logo=open-source-initiative&logoColor=white&style=flat-square"
      alt="license"
    /></a>
  <a href="https://github.com/bofe-dev/bofe-applets/commits/main">
    <img
      src="https://img.shields.io/github/last-commit/bofe-dev/bofe-applets?logo=git&logoColor=white&style=flat-square"
      alt="last commit"
    /></a>
  <a href="https://github.com/bofe-dev/bofe-applets/actions/workflows/ci.yaml">
    <img
      src="https://img.shields.io/github/actions/workflow/status/bofe-dev/bofe-applets/ci.yaml?label=CI&logo=github&style=flat-square"
      alt="CI"
    /></a>
  <a href="https://github.com/bofe-dev/bofe-applets/actions/workflows/cd.yaml">
    <img
      src="https://img.shields.io/github/actions/workflow/status/bofe-dev/bofe-applets/cd.yaml?label=CD&logo=github&style=flat-square"
      alt="CD"
    /></a>
  <a href="https://github.com/bofe-dev/bofe-applets/releases/latest">
    <img
      src="https://img.shields.io/github/v/release/bofe-dev/bofe-applets?include_prereleases&logo=rocket&logoColor=white&style=flat-square"
      alt="release"
    /></a>
</p>

**Bofe** is a free and open-source cloud storage platform built entirely with Rust. With a multiplatform application powered by Leptos, for uploading, browsing, and managing files.

> [!NOTE]
> This repository contains the applets for the frontent (mobile/web) application of the project.
>
> - To see the backend, go to [github.com/bofe-dev/bofe](https://github.com/bofe-dev/bofe).
> - To see the frontend (mobile/web) application, go to [github.com/bofe-dev/bofe-app](https://github.com/bofe-dev/bofe-app).

# Collection

- [ ] Document Viewer.
- [ ] Notepad.
- [ ] Kanban Board.

## Extra steps

### Document Viewer

Download the PDFium WebAssembly assets before building:

```bash
mkdir -p document-viewer/public/pdfium
curl -fsSL -o /tmp/pdfium-wasm.zip \
  https://github.com/paulocoutinhox/pdfium-lib/releases/download/latest/wasm.zip
unzip -jo /tmp/pdfium-wasm.zip \
  release/node/pdfium.js release/node/pdfium.wasm \
  -d document-viewer/public/pdfium
rm /tmp/pdfium-wasm.zip
```

## License

This project is open-source and available under the GNU Affero General Public License v3.0 (AGPL v3). Please see the [LICENSE](https://github.com/bofe-dev/bofe-applets/blob/main/LICENSE) file for more details.
