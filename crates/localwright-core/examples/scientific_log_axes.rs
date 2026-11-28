//! Reproducible scientific log-axis SVG and PDF exports.
//!
//! Run with:
//! `cargo run -p localwright-core --example scientific_log_axes --features figure-pdf -- figure.svg figure.pdf`

use localwright_core::{
    figure::{
        export_line_series_pdf_configured, export_line_series_svg_configured, AxisScale,
        FigureConfig, FigureDimensions, FigureLabels, FigureSeries, SeriesStyle, TickFormat,
    },
    Error,
};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let svg_path = args
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| Error::input("provide an SVG output path"))?;
    let pdf_path = args
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| Error::input("provide a PDF output path"))?;
    if args.next().is_some() {
        return Err(Error::input("expected exactly two output paths").into());
    }

    let observed = [(0.1, 1.2), (0.5, 3.5), (1.0, 11.0), (10.0, 92.0)];
    let predicted = [(0.1, 1.0), (0.5, 4.0), (1.0, 10.0), (10.0, 100.0)];
    let series = [
        FigureSeries::new(
            "Observed",
            &observed,
            SeriesStyle {
                color: "#440154",
                marker: localwright_core::figure::Marker::Circle,
                dashed: false,
            },
        ),
        FigureSeries::new(
            "Predicted",
            &predicted,
            SeriesStyle {
                color: "#21918c",
                marker: localwright_core::figure::Marker::Triangle,
                dashed: true,
            },
        ),
    ];
    let config = FigureConfig {
        x_scale: AxisScale::Log10,
        y_scale: AxisScale::Log10,
        tick_count: 5,
        tick_format: TickFormat::Scientific {
            significant_digits: 3,
        },
        show_legend: true,
    };
    let labels = FigureLabels {
        title: "Observed and predicted values",
        x_axis: "Input concentration (mg/L)",
        y_axis: "Response (a.u.)",
    };

    export_line_series_svg_configured(&svg_path, &series, 1200, 720, labels, config)?;
    export_line_series_pdf_configured(
        &pdf_path,
        &series,
        FigureDimensions::new(180.0, 108.0),
        labels,
        config,
    )?;
    Ok(())
}
