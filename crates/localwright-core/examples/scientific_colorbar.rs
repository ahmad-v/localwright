//! Produce matched SVG and physical-size PDF scalar-color figures.
//!
//! The sample field is synthetic and illustrates the colorbar API; it is not a
//! scientific result. Values are mapped linearly through the bundled viridis
//! palette and clipped to explicit limits so another figure can share them.
//!
//! Run with:
//! `cargo run -p localwright-core --features figure-pdf --example scientific_colorbar -- field.svg field.pdf`

use localwright_core::{
    figure::{
        export_color_mapped_scatter_pdf, export_color_mapped_scatter_svg, ColorMappedPoint,
        ColorMappedScatterConfig, ColorbarConfig, FigureDimensions, FigureLabels,
    },
    palettes::palette,
    Error,
};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let svg_path = args
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| Error::input("provide a new SVG output path"))?;
    let pdf_path = args
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| Error::input("provide a new PDF output path"))?;
    if args.next().is_some() {
        return Err(Error::input("provide exactly two new output paths").into());
    }

    let points = [
        ColorMappedPoint {
            x: 0.0,
            y: 0.0,
            value: 1.2,
        },
        ColorMappedPoint {
            x: 1.0,
            y: 0.5,
            value: 2.8,
        },
        ColorMappedPoint {
            x: 2.0,
            y: 1.0,
            value: 4.0,
        },
        ColorMappedPoint {
            x: 3.0,
            y: 0.25,
            value: 6.4,
        },
        ColorMappedPoint {
            x: 4.0,
            y: 1.25,
            value: 8.7,
        },
    ];
    let labels = FigureLabels {
        title: "Synthetic scalar field",
        x_axis: "Distance (m)",
        y_axis: "Elapsed time (s)",
    };
    let axes = ColorMappedScatterConfig::default();
    let colorbar = ColorbarConfig {
        palette: palette("viridis").ok_or_else(|| Error::input("palette is not bundled"))?,
        label: "Synthetic response (a.u.)",
        minimum: Some(0.0),
        maximum: Some(10.0),
        center: None,
        tick_count: 6,
        tick_format: localwright_core::figure::TickFormat::Fixed { decimals: 1 },
    };

    export_color_mapped_scatter_svg(&svg_path, &points, 1200, 720, labels, axes, colorbar)?;
    export_color_mapped_scatter_pdf(
        &pdf_path,
        &points,
        FigureDimensions::new(180.0, 108.0),
        labels,
        axes,
        colorbar,
    )?;
    Ok(())
}
