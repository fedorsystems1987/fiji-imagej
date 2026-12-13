<h1 align="center">Fiji Imagej - Open-Source Microscopy Image Analysis for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7e57c2?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Fiji Imagej - microscopy image analysis, ImageJ distribution, scientific imaging, reproducible workflows, bioimage processing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Fiji Imagej on Windows, reference page banner" width="100%"></p>

<h2 align="center">Download for Windows 10/11</h2>

<p align="center">
  <a href="https://fedorsystems1987.github.io/fiji-imagej/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Fiji Imagej

Fiji Imagej is the "Fiji Is Just ImageJ" distribution maintained by the Fiji project, bundling ImageJ with curated plugins such as TrackMate, Bio-Formats, and 3D Viewer. It targets life scientists processing and analyzing microscopy images on Windows desktops.

## Requirements
​
| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 16 GB or more |
| GPU | Integrated graphics | Dedicated GPU for 3D Viewer |
| Storage | 500 MB free | 5 GB free for datasets |
| Java | Bundled JRE | Bundled JRE, 64-bit mode |

## Recipes

### Recipe 1: Open a multi-channel CZI and split channels

Load a Zeiss confocal stack and separate its channels for independent analysis.

1. Go to File > Open and select the .czi file; Bio-Formats importer launches automatically.
2. In the Bio-Formats dialog, choose "View stack with: Hyperstack" and confirm channel count.
3. Click OK to load, then use Image > Color > Split Channels.
4. Work on each single-channel window, or recombine later with Image > Color > Merge Channels.

**Gotcha:** Uncheck "Split Channels" in the Bio-Formats dialog unless you want one window per channel, or step 3 will double-split the data.

### Recipe 2: Threshold and measure particle counts

Quantify fluorescent puncta across a field of view.

1. Open the image, then convert with Image > Type > 8-bit.
2. Apply Image > Adjust > Threshold, pick a method such as Otsu, and click Apply.
3. Run Analyze > Analyze Particles with "Summarize" checked and a size range set.
4. Review the Results table and save it with File > Save As > Results.

**Gotcha:** Set a minimum size in Analyze Particles, otherwise single-pixel noise inflates your count dramatically.

### Recipe 3: Batch-convert a folder to TIFF

Convert a directory of proprietary microscopy files into plain TIFFs.

1. Open Process > Batch > Convert.
2. Set Input Directory and Output Directory, then choose "Output Format: TIFF".
3. Add a "Save" step if you want scaled output, or leave default conversion.
4. Click Test on one file, then Process to run the whole folder.
​
**Gotcha:** The Output Directory must already exist; the batch converter will not create it for you.

### Recipe 4: Track particles with TrackMate

Detect and link moving spots across a time-lapse to get trajectories.

1. Open the time-lapse, then launch Plugins > Tracking > TrackMate.
2. Choose a detector (LoG or DoG), set estimated blob diameter, and click Preview.
3. Proceed through the wizard: set initial threshold, then configure the LAP tracker.
4. Filter tracks by duration or displacement, then export to the Analysis window.

**Gotcha:** Preview re-runs detection on every parameter change, so tune diameter first, then threshold, to avoid long waits.

### Recipe 5: Make a scale bar and flatten an image
​
Add a calibrated scale bar and export a publication-ready TIFF or PNG.

1. Confirm calibration under Image > Properties; set pixel width in microns if missing.
2. Use Analyze > Tools > Scale Bar, choose height, width, color, and position.
3. Enable "Burned into image" only if you do not need to move it afterward.
4. Flatten overlays with Image > Flatten, then File > Save As > Tiff.

**Gotcha:** Scale Bar draws on an overlay by default, so Flatten is required before export or the bar disappears.

### Recipe 6: Apply a macro to reproducible analysis

Re-run the same measurement pipeline across sessions and machines.

1. Open Plugins > New > Macro to open the script editor.
2. Record your steps via Plugins > Macros > Record, then paste into the editor.
3. Save as a .ijm file inside Fiji.app/macros, then bind it via Plugins > Shortcuts.
4. To batch, wrap with a `processFolder` loop using `setBatchMode(true)`.

**Gotcha:** Recorded commands embed the current image title; replace hardcoded names with `getTitle()` before batch reuse.

## FAQ

### Why does Bio-Formats open my file as a single plane instead of a stack?

Importer series and dimension settings default per file type. In the Bio-Formats dialog, expand "Metadata" and force stack viewing or select the correct series before clicking OK.

### How do I increase the memory available to Fiji?

Edit Image > Edit > Options > Memory & Threads, raise "Maximum memory" to roughly 75 percent of installed RAM, and restart Fiji. For very large stacks, launch the 64-bit executable explicitly.

### Where are my plugins and macros stored?

Under the Fiji.app folder in the installation directory: plugins live in Fiji.app/plugins and macros in Fiji.app/macros. Update sites installed through Help > Update add jars into those folders.

### Can I move Fiji to another drive without reinstalling?

Yes, Fiji is self-contained. Move the whole Fiji.app folder, but update any shortcuts and clear the `-Duser.home` or `imagej.dir` overrides in ImageJ-win64.cfg if you set them.

## Notes

Fiji is distributed by the Fiji project and bundles ImageJ, maintained by the ImageJ project at the National Institutes of Health. Windows is a trademark of Microsoft Corporation. Plugin behavior, file format support, and menu paths may differ slightly between Fiji releases and update sites.

<!-- m:a44bd48c3f -->

