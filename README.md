<h1 align="center">Igv - Image Viewer and Batch Editor on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-166534?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Igv - image viewer, batch conversion, metadata editor, screenshot tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Igv on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://fluxsnow17.github.io/igv/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Igv

Igv is a Windows image viewer and editor from the Igv project. It opens common image formats, converts files in batches, edits metadata, and captures screenshots from a single window.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.5 GHz |
| RAM | 4 GB | 8 GB |
| GPU | DirectX 10 capable | DirectX 12 capable |
| Storage | 300 MB free | 1 GB free |
| Formats | JPEG, PNG, BMP, GIF | Adds TIFF, WebP, HEIC, RAW |

## Recipes

### Recipe 1: Batch convert a folder of PNGs to JPEG

Convert an entire folder in one pass instead of saving files one by one.

1. Open Igv and press `Ctrl+B` to open the Batch Convert dialog.
2. Click Add Folder and select the folder holding your PNGs.
3. Set Output Format to JPEG and adjust the quality slider.
4. Choose an output folder and click Start.

**Gotcha:** Transparent areas become white unless you pick a background color in the JPEG options.

### Recipe 2: Crop and resize a screenshot for a bug report

Trim a captured screen region and scale it down before attaching it.

1. Press the Screenshot button on the toolbar and drag the capture region.
2. In the editor, click Crop and drag the handles to the area you need.
3. Open Image > Resize, set width to 1200 px, and keep aspect ratio locked.
4. Use File > Save As and pick PNG.
​
**Gotcha:** The screenshot tool captures the active monitor by default, so switch monitors first if you work on a multi-display setup.

### Recipe 3: Strip EXIF data before uploading photos

Remove camera and location metadata from files you plan to share.

1. Select the photos in the Igv browser pane.
2. Open Metadata > Edit EXIF.
3. Click Remove All Fields, then confirm the removal list.
4. Save with `Ctrl+S` or use Save As to keep the originals.

**Gotcha:** Removal is permanent on save, so work on copies if you may need the original EXIF later.

### Recipe 4: Rotate a batch of phone photos by EXIF orientation

Fix sideways photos that were shot in portrait mode.
​
1. Load the folder in Igv and select all images.
2. Open Batch > Auto Rotate from EXIF.
3. Preview the orientation changes in the list.
4. Click Apply and save the rotated files.

**Gotcha:** Photos whose EXIF orientation tag was already stripped will not rotate, so check the preview list before applying.

### Recipe 5: Convert HEIC files from an iPhone to PNG

Make iPhone photos readable in apps that reject HEIC.

1. Press `Ctrl+B` and add the HEIC files or folder.
2. Set Output Format to PNG.
3. Enable Keep Folder Structure so subfolders stay organized.
4. Click Start and wait for the progress bar to finish.

**Gotcha:** Live Photos export as a single still frame, and the paired video clip is not carried over.

### Recipe 6: Take a delayed screenshot of a menu

Capture a dropdown or context menu that closes when you click elsewhere.

1. Click the Screenshot button and choose Delayed Capture.
2. Set the delay to 5 seconds and click Start.
3. Open the menu or dialog you want to capture.
4. Wait for the shutter sound, then save from the editor.

**Gotcha:** The delay timer restarts if you press the global hotkey again, so press it only once.

## FAQ

### Does Igv support RAW files from DSLR cameras?

Yes. Igv reads common RAW formats including CR2, NEF, and ARW. RAW files open in the viewer and can be converted to JPEG or TIFF through Batch Convert.

### Can I edit metadata on multiple files at once?

Yes. Select several files in the browser, open Metadata > Edit EXIF, and changes such as artist, copyright, or keywords apply to the whole selection.

### Where does Igv save screenshots by default?

Screenshots land in the Pictures\Igv Screenshots folder unless you change the path under Settings > Screenshot. Each capture opens in the editor before saving.

### Does batch conversion overwrite the original files?

No. Batch Convert writes to the output folder you choose. If you leave the output folder empty, Igv asks before writing files back into the source folder.

## Notes

Igv is a product of the Igv project. Windows is a trademark of Microsoft Corporation. Other file format names such as JPEG, PNG, HEIC, and TIFF belong to their respective standards bodies and vendors.

<!-- m:a5bffc0d63 -->
