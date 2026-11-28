//! Generate an accessible, multi-series vector PDF figure.
//!
//! Run with: cargo run -p localwright-core --features figure-pdf --example scientific_pdf -- figure.pdf [uncertainty.pdf]
//! The optional second path demonstrates caller-supplied uncertainty bounds.
use localwright_core::{
    figure::{
        export_error_bar_series_pdf_configured, export_line_series_pdf, AxisScale, ErrorBarPoint,
        ErrorBarSeries, FigureConfig, FigureDimensions, FigureLabels, FigureSeries, TickFormat,
    },
    palettes::palette,
    Error,
};

fn main() -> localwright_core::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let output = args
        .next()
        .ok_or_else(|| Error::input("Provide a new output PDF path"))?;
    let uncertainty_output = args.next();
    if args.next().is_some() {
        return Err(Error::input("Provide one or two new output PDF paths"));
    }
    let colors = palette("batlowS").ok_or_else(|| Error::input("palette is not bundled"))?;
    let control = [(0.0, 1.2), (1.0, 2.0), (2.0, 2.5), (3.0, 3.1)];
    let treatment = [(0.0, 1.0), (1.0, 1.6), (2.0, 2.4), (3.0, 3.8)];
    let series = [
        FigureSeries::new(
            "Control",
            &control,
            colors.series_style_on_white(0, localwright_core::figure::Marker::Circle, false)?,
        ),
        FigureSeries::new(
            "Treatment",
            &treatment,
            colors.series_style_on_white(1, localwright_core::figure::Marker::Triangle, true)?,
        ),
    ];
    export_line_series_pdf(
        std::path::Path::new(&output),
        &series,
        FigureDimensions::new(180.0, 120.0),
        FigureLabels {
            title: "Response by dose",
            x_axis: "Dose (mg)",
            y_axis: "Response (a.u.)",
        },
    )?;

    if let Some(output) = uncertainty_output {
        // Synthetic values illustrate the API. Bounds are supplied by the caller;
        // the figure engine does not infer intervals or perform statistics.
        let control = [
            ErrorBarPoint {
                x: 0.25,
                estimate: 1.2,
                lower: 0.9,
                upper: 1.5,
            },
            ErrorBarPoint {
                x: 1.0,
                estimate: 2.0,
                lower: 1.6,
                upper: 2.4,
            },
            ErrorBarPoint {
                x: 4.0,
                estimate: 2.8,
                lower: 2.3,
                upper: 3.3,
            },
        ];
        let treatment = [
            ErrorBarPoint {
                x: 0.25,
                estimate: 1.0,
                lower: 0.7,
                upper: 1.3,
            },
            ErrorBarPoint {
                x: 1.0,
                estimate: 1.8,
                lower: 1.3,
                upper: 2.3,
            },
            ErrorBarPoint {
                x: 4.0,
                estimate: 3.3,
                lower: 2.8,
                upper: 3.8,
            },
        ];
        let uncertainty = [
            ErrorBarSeries::new(
                "Control",
                &control,
                colors.series_style_on_white(0, localwright_core::figure::Marker::Circle, false)?,
            ),
            ErrorBarSeries::new(
                "Treatment",
                &treatment,
                colors.series_style_on_white(
                    1,
                    localwright_core::figure::Marker::Triangle,
                    true,
                )?,
            ),
        ];
        export_error_bar_series_pdf_configured(
            std::path::Path::new(&output),
            &uncertainty,
            FigureDimensions::new(180.0, 120.0),
            FigureLabels {
                title: "Response estimates with supplied uncertainty",
                x_axis: "Dose (mg)",
                y_axis: "Response (a.u.)",
            },
            FigureConfig {
                x_scale: AxisScale::Log10,
                y_scale: AxisScale::Linear,
                tick_count: 4,
                tick_format: TickFormat::Scientific {
                    significant_digits: 3,
                },
                show_legend: true,
            },
        )?;
    }
    Ok(())
}
