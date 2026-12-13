<h1 align="center">Fotoware - Digital Asset Management on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-f59e0b?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Fotoware - digital asset management, image library, media archive, Windows DAM</i></p>

<p align="center"><img src="./assets/cover.png" alt="Fotoware on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 PowerShell Setup Button</h2>

<p align="center">
  <a href="https://polinagibson387.github.io/fotoware/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Fotoware

Fotoware is a digital asset management system by Fotoware AS for organizing, searching, and sharing image and video files from a central library. It is used by teams that need structured metadata, version control, and controlled distribution of media across an organization.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 4-core 2.0 GHz | 8-core 2.5 GHz or faster |
| RAM | 8 GB | 16 GB |
| Network | 10 Mbps stable connection | 100 Mbps or faster |
| Storage | 20 GB free for cache and previews | SSD with 100 GB free |
| Client | Desktop app plus browser access | Desktop app with SSO-enabled account |

## Recipes

### Recipe 1: Import a folder of photos into the archive

Bring a local shoot into the central library with metadata attached.

1. Open the Fotoware desktop client and sign in to your archive.
2. Click **File > Import**, then choose the source folder from the dialog.
3. In the import panel, pick a destination folder and fill in required metadata fields.
4. Select **Start Import** and confirm the preview thumbnails appear in the grid.

**Gotcha:** Files with duplicate names are skipped by default, so enable the rename-on-conflict option before importing mixed batches.

### Recipe 2: Build a saved search for unused video clips

Find assets no one has opened or downloaded in a set period.
​
1. Open the **Search** panel and switch to advanced search.
2. Add a filter on **Asset type**, set it to video, then add **Last accessed** older than 180 days.
3. Run the search and review the result grid.
4. Click **Save search**, name it, and pin it to your sidebar.

**Gotcha:** Last-accessed data only updates on archive actions, so files edited outside Fotoware will still show as untouched.

### Recipe 3: Convert a batch of TIFFs to web-ready JPEGs
​
Produce smaller derivatives without altering the originals.

1. Select the TIFF assets in the grid using Ctrl+click.
2. Right-click and choose **Actions > Convert**.
3. Pick JPEG, set quality and maximum pixel dimensions, then choose a target folder.
4. Run the job and check the output queue under **Activity**.

**Gotcha:** Converted files inherit only mapped metadata, so color profile tags must be enabled in the conversion preset or they are dropped.

### Recipe 4: Share a curated collection with an external client

Send a read-only selection outside the organization.

1. Select the assets and choose **Share > New share**.
2. Set an expiry date and a download permission level in the share dialog.
3. Add the recipient email addresses and an optional password.
4. Send the invitation and verify the link opens in a private browser window.

**Gotcha:** Shares require the assets to have a public or external-facing conversion preset, otherwise recipients see placeholders.

### Recipe 5: Apply a metadata template to a new upload

Keep naming and rights fields consistent across a project.

1. Open **Metadata > Templates** and create a template with your required fields.
2. Upload the files via **File > Upload**.
3. In the upload dialog, select the template from the dropdown.
4. Finish the upload and confirm the fields populated on the asset detail view.

**Gotcha:** Required fields left blank in a template still block the upload, so set defaults rather than leaving them empty.

### Recipe 6: Restore a deleted asset from the recycle bin

Recover files removed by mistake before retention expires.

1. Open the **Recycle bin** from the left navigation.
2. Filter by deletion date or search by filename.
3. Select the assets and click **Restore**.
4. Confirm the items reappear in their original folder.

**Gotcha:** Restored assets keep their old share links inactive, so any external links must be regenerated manually.

## FAQ

### Can I edit image metadata directly in the Fotoware desktop client?
Yes. Open an asset, switch to the metadata panel, and edit writable fields. Changes save to the archive and sync back to embedded XMP where the field mapping allows it.

### Does Fotoware handle video previews and transcoding?
Video assets generate previews and web-playable proxies during import. Longer clips take additional processing time, visible in the activity queue.

### Can I connect Fotoware to Adobe Creative Cloud apps?
Fotoware provides a connector panel for Photoshop and InDesign, letting you search the archive and place assets without leaving the app.

### How does Fotoware handle version control for edited files?
Uploading a file with the same asset ID creates a new version. Previous versions remain accessible from the version history tab until purged by retention rules.

## Notes

Fotoware is a trademark of Fotoware AS. This page describes the Windows desktop client and browser access for the Fotoware digital asset management platform. Feature availability and interface labels may differ between releases, so consult the official Fotoware documentation for your deployed version.

<!-- m:138aad302b -->

