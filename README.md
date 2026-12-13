<h1 align="center">Bentley Maxsurf - Ship and Yacht Design Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3fb950?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Bentley Maxsurf - naval architecture, hull modelling, stability analysis, hydrodynamics</i></p>

<p align="center"><img src="./assets/cover.png" alt="Bentley Maxsurf on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Click to Install</h2>

<p align="center">
  <a href="https://codeloopwolf.github.io/bentley-maxsurf/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Bentley Maxsurf

Bentley Maxsurf is a ship and yacht design suite from Bentley Systems for Windows. It combines hull surface modelling, stability analysis and hydrodynamic performance prediction for naval architects and marine engineers working on vessel design.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.5 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 compatible, 2 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 10 GB free space | SSD with 20 GB free space |
| Design workflow | Single-monitor layout | Dual-monitor for model and analysis views |

## Recipes

### Recipe 1: Model a hull surface from a table of offsets

Build a fair hull surface from station, buttock and waterline data.

1. Open Maxsurf and choose File > New, then set the design length and units in Design Properties.
2. Add stations via the Markers and Stations tools, entering offsets from your table.
3. Use Surface > Loft or the Control Point tools to generate the hull surface from the marker grid.
4. Run Display > Fairing to inspect curvature and adjust control points until the surface is fair.
5. Save as a .msd design file.

**Gotcha:** Marker data in the wrong unit system is the most common cause of a distorted surface, so confirm units before lofts.

### Recipe 2: Run a hydrostatics calculation at a target draft
​
Get displaced volume, LCB and waterplane data at a specified draft.

1. Open your design and select Analysis > Hydrostatics.
2. Set the draft or trim condition in the calculation dialog.
3. Choose the range of heel angles if you need a curve, otherwise keep zero heel.
4. Run the calculation and review the results in the report window, then export to PDF or spreadsheet.

**Gotcha:** A hull surface with gaps or non-manifold patches will return zero or invalid volume, so check the surface first.

### Recipe 3: Generate a GZ stability curve and check IMO criteria

Produce a righting lever curve and test it against intact stability rules.

1. Open Analysis > Stability and confirm the loading condition and displacement.
2. Define the center of gravity and any tank contents in the loading condition.
3. Set heel range from 0 to 90 degrees and run the GZ calculation.
4. Apply the relevant IMO or flag-state criteria in the criteria dialog to see pass or fail per rule.
5. Export the curve and compliance report.

**Gotcha:** Free surface moments from partially filled tanks lower GZ noticeably, so include tank fill levels before judging criteria.

### Recipe 4: Predict resistance and power with the resistance module

Estimate calm-water resistance across a speed range for a design speed study.

1. Open Analysis > Resistance and select the appropriate prediction method for your hull type.
2. Enter the speed range and the required hull parameters, such as displacement and wetted surface.
3. Run the analysis and review the resistance versus speed plot.
4. Add the propulsive coefficient to estimate required power at each speed.
​
**Gotcha:** Prediction methods have validity ranges for Froude number and hull form, so check that your speed range falls inside the method's limits.

### Recipe 5: Export a lines plan and surface to CAD

Produce 2D drawings and exchange geometry with other CAD tools.

1. Open File > Export and choose the lines plan or drawing output.
2. Select which views to include, such as body plan, profile and plan.
3. Set scale and paper size, then generate the drawing.
4. For geometry exchange, export the surface as IGES or DXF for downstream CAD.

**Gotcha:** Exporting control point meshes rather than faired surfaces produces faceted geometry in the CAD tool, so fair the hull before export.

### Recipe 6: Compare two design variants side by side

Assess how a change in hull form affects hydrostatics and performance.

1. Save the current design as a new .msd file to create a variant.
2. Modify the hull surface, such as beam or deadrise, in the variant file.
3. Re-run hydrostatics and resistance on both designs.
4. Compare the result reports to quantify the effect of the change.

**Gotcha:** Forgetting to update the loading condition after a form change skews the comparison, so recheck displacement and LCG on both files.

## FAQ

### Can Maxsurf import hull geometry from other CAD packages?

Yes, Maxsurf imports surfaces and point data from IGES and DXF files, which can then be converted or faired inside the modelling environment.

### Does Maxsurf handle both monohulls and multihulls in stability analysis?

Maxsurf stability analysis supports monohull and multihull configurations, with heel and trim calculations adapted to the selected configuration.

### What file format does Maxsurf use for saved designs?

Designs are saved in the native .msd format, and analysis results and drawings can be exported to PDF, spreadsheet and CAD formats.

### Can I link tank definitions to stability loading conditions?

Yes, tank geometry and fill levels are defined in the model and referenced by loading conditions, so free surface effects carry into GZ calculations.

## Notes

Bentley Maxsurf is a product of Bentley Systems. Windows is a trademark of Microsoft Corporation. All product names and trademarks are acknowledged as the property of their respective owners.

<!-- m:a77c323a27 -->

