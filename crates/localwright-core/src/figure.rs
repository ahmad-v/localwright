//! Minimal print-oriented vector figure export, separate from UI theme.
use crate::{
    palettes::{PaletteKind, ScientificPalette},
    write_bytes, Error, Result,
};
use std::{fmt::Write, path::Path};

/// Physical dimensions for PDF export. SVG output uses CSS pixels at 96 DPI,
/// so the PDF page preserves the same figure layout at the requested size.
#[cfg(feature = "figure-pdf")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigureDimensions {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[cfg(feature = "figure-pdf")]
impl FigureDimensions {
    pub const fn new(width_mm: f64, height_mm: f64) -> Self {
        Self {
            width_mm,
            height_mm,
        }
    }

    fn css_pixels(self) -> Result<(u32, u32)> {
        fn dimension(mm: f64) -> Option<u32> {
            if !mm.is_finite() || mm <= 0.0 {
                return None;
            }
            let pixels = (mm * 96.0 / 25.4).round();
            if !(200.0..=4000.0).contains(&pixels) {
                return None;
            }
            Some(pixels as u32)
        }

        let width = dimension(self.width_mm).ok_or_else(|| {
            Error::input("Figure width must map to 200..=4000 CSS pixels at 96 DPI")
        })?;
        let height = dimension(self.height_mm).ok_or_else(|| {
            Error::input("Figure height must map to 200..=4000 CSS pixels at 96 DPI")
        })?;
        Ok((width, height))
    }
}

/// Marker geometry for monochrome-safe and color-vision-accessible figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    Circle,
    Square,
    Triangle,
    Diamond,
    Cross,
}

/// A reusable print-oriented style for a scientific series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeriesStyle {
    /// CSS color; only validated `#RRGGBB` values are accepted.
    pub color: &'static str,
    pub marker: Marker,
    /// Use a dashed line to distinguish series without relying on color.
    pub dashed: bool,
}

/// One named series in a shared-axis scientific line or scatter figure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigureSeries<'a> {
    /// Human-readable series label shown in the figure legend.
    pub label: &'a str,
    /// Ordered data-coordinate points.
    pub points: &'a [(f64, f64)],
    /// Palette-selected color, marker and line-style channels.
    pub style: SeriesStyle,
}

impl<'a> FigureSeries<'a> {
    /// Construct a named series from points and a validated-at-render style.
    pub const fn new(label: &'a str, points: &'a [(f64, f64)], style: SeriesStyle) -> Self {
        Self {
            label,
            points,
            style,
        }
    }
}

/// One estimate with finite lower and upper uncertainty bounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErrorBarPoint {
    pub x: f64,
    pub estimate: f64,
    pub lower: f64,
    pub upper: f64,
}

/// One named uncertainty series rendered with a marker and vertical error bars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErrorBarSeries<'a> {
    pub label: &'a str,
    pub points: &'a [ErrorBarPoint],
    pub style: SeriesStyle,
}

impl<'a> ErrorBarSeries<'a> {
    pub const fn new(label: &'a str, points: &'a [ErrorBarPoint], style: SeriesStyle) -> Self {
        Self {
            label,
            points,
            style,
        }
    }
}

/// Descriptive labels rendered into a scientific figure's visible title and axes.
/// Text is bounded and escaped before it is inserted into SVG markup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FigureLabels<'a> {
    pub title: &'a str,
    pub x_axis: &'a str,
    pub y_axis: &'a str,
}

/// Coordinate transformation used by one plot axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisScale {
    /// Equal distances represent equal value differences.
    Linear,
    /// Equal distances represent equal powers of ten.
    Log10,
}

/// Numeric format for generated axis tick labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickFormat {
    /// Fixed decimal precision, from zero through eight digits.
    Fixed { decimals: u8 },
    /// Scientific notation with one through eight significant digits.
    Scientific { significant_digits: u8 },
}

/// Reproducible axis and legend controls for a scientific figure.
///
/// Axis labels are supplied through [`FigureLabels`] and may include units,
/// such as `Time (s)` or `Concentration (mg/L)`. These settings affect both
/// SVG generation and PDF exports that use the same renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FigureConfig {
    pub x_scale: AxisScale,
    pub y_scale: AxisScale,
    /// Number of evenly spaced ticks (in transformed coordinates), 2..=12.
    pub tick_count: u8,
    pub tick_format: TickFormat,
    pub show_legend: bool,
}

/// One point whose marker color represents a measured scalar value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorMappedPoint {
    pub x: f64,
    pub y: f64,
    pub value: f64,
}

/// Axis settings for a scalar-color scatter plot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorMappedScatterConfig {
    pub x_scale: AxisScale,
    pub y_scale: AxisScale,
    pub axis_tick_count: u8,
    pub axis_tick_format: TickFormat,
}

impl Default for ColorMappedScatterConfig {
    fn default() -> Self {
        Self {
            x_scale: AxisScale::Linear,
            y_scale: AxisScale::Linear,
            axis_tick_count: 4,
            axis_tick_format: TickFormat::Fixed { decimals: 2 },
        }
    }
}

/// Reproducible continuous color mapping and its visible colorbar.
///
/// Diverging palettes require an explicit meaningful `center`; half the palette
/// is mapped linearly from the minimum to the center and half from the center
/// to the maximum. Sequential palettes use one linear minimum-to-maximum map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorbarConfig<'a> {
    pub palette: &'a ScientificPalette,
    pub label: &'a str,
    /// Optional fixed limits for comparisons across figures. Supply both or neither.
    /// Values outside fixed limits are clipped to the nearest palette endpoint.
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    /// Meaningful midpoint required for diverging palettes; invalid for sequential maps.
    pub center: Option<f64>,
    pub tick_count: u8,
    pub tick_format: TickFormat,
}

impl Default for FigureConfig {
    fn default() -> Self {
        Self {
            x_scale: AxisScale::Linear,
            y_scale: AxisScale::Linear,
            tick_count: 4,
            tick_format: TickFormat::Fixed { decimals: 2 },
            show_legend: true,
        }
    }
}

impl FigureConfig {
    fn validate(self) -> Result<Self> {
        if !(2..=12).contains(&self.tick_count) {
            return Err(Error::input("Figure tick count must be in 2..=12"));
        }
        match self.tick_format {
            TickFormat::Fixed { decimals } if decimals <= 8 => {}
            TickFormat::Scientific { significant_digits }
                if (1..=8).contains(&significant_digits) => {}
            _ => return Err(Error::input("Invalid figure tick precision")),
        }
        Ok(self)
    }
}

impl FigureLabels<'_> {
    fn validate(self) -> Result<Self> {
        for label in [self.title, self.x_axis, self.y_axis] {
            if label.chars().count() > 256 || label.chars().any(char::is_control) {
                return Err(Error::input(
                    "Figure labels must contain at most 256 printable characters",
                ));
            }
        }
        Ok(self)
    }
}

fn validate_printable_label(label: &str, name: &str) -> Result<()> {
    if label.chars().count() > 256 || label.chars().any(char::is_control) {
        return Err(Error::input(format!(
            "{name} must contain at most 256 printable characters"
        )));
    }
    Ok(())
}

impl SeriesStyle {
    /// A black, solid circle style suitable for monochrome export.
    pub const MONOCHROME: Self = Self {
        color: "#000000",
        marker: Marker::Circle,
        dashed: false,
    };

    /// Select a black-only line style with a distinct marker and dash pattern.
    ///
    /// The first five series use solid lines and the next five use dashed
    /// lines. Each group cycles through five distinct markers, providing ten
    /// distinguishable combinations before the style set repeats. This is a
    /// useful starting point for print-safe figures; labels and legends remain
    /// necessary for interpretation.
    pub fn monochrome_line(series_index: usize) -> Result<Self> {
        const MARKERS: [Marker; 5] = [
            Marker::Circle,
            Marker::Square,
            Marker::Triangle,
            Marker::Diamond,
            Marker::Cross,
        ];
        if series_index >= MARKERS.len() * 2 {
            return Err(Error::input(
                "Monochrome line styles support at most ten distinct series",
            ));
        }
        Ok(Self {
            color: "#000000",
            marker: MARKERS[series_index % MARKERS.len()],
            dashed: series_index >= MARKERS.len(),
        })
    }

    /// Select a black-only scatter style with a distinct point marker.
    ///
    /// Scatter series have no connecting stroke, so dash patterns cannot
    /// distinguish them. This method provides five marker styles and rejects
    /// larger indices instead of silently assigning a duplicate.
    pub fn monochrome_scatter(series_index: usize) -> Result<Self> {
        const MARKERS: [Marker; 5] = [
            Marker::Circle,
            Marker::Square,
            Marker::Triangle,
            Marker::Diamond,
            Marker::Cross,
        ];
        let marker = MARKERS.get(series_index).copied().ok_or_else(|| {
            Error::input("Monochrome scatter styles support at most five distinct series")
        })?;
        Ok(Self {
            color: "#000000",
            marker,
            dashed: false,
        })
    }

    fn validate(self) -> Result<Self> {
        let bytes = self.color.as_bytes();
        if bytes.len() != 7 || bytes[0] != b'#' || !bytes[1..].iter().all(u8::is_ascii_hexdigit) {
            return Err(Error::input("Series color must be a #RRGGBB value"));
        }
        Ok(self)
    }
}
/// Render a monochrome scatterplot with explicit axes and no raster content.
/// Points are in data units. The plot uses fixed margins and labels numeric bounds.
pub fn scatter_svg(points: &[(f64, f64)], width: u32, height: u32) -> Result<String> {
    plot_svg(
        points,
        width,
        height,
        PlotKind::Scatter,
        SeriesStyle::MONOCHROME,
        None,
    )
}

/// Render a monochrome line chart connecting points in supplied order.
pub fn line_svg(points: &[(f64, f64)], width: u32, height: u32) -> Result<String> {
    if points.len() < 2 {
        return Err(Error::input("A line chart requires at least two points"));
    }
    plot_svg(
        points,
        width,
        height,
        PlotKind::Line,
        SeriesStyle::MONOCHROME,
        None,
    )
}

/// Render a scatter plot with a validated color and a non-color marker channel.
pub fn scatter_svg_styled(
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    style: SeriesStyle,
) -> Result<String> {
    let style = style.validate()?;
    plot_svg(points, width, height, PlotKind::Scatter, style, None)
}

/// Render a line plot with color and dash pattern as independent series channels.
pub fn line_svg_styled(
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    style: SeriesStyle,
) -> Result<String> {
    let style = style.validate()?;
    plot_svg(points, width, height, PlotKind::Line, style, None)
}

/// Render a scatterplot with visible title and scientific axis labels.
pub fn scatter_svg_labeled(
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    style: SeriesStyle,
    labels: FigureLabels<'_>,
) -> Result<String> {
    plot_svg(
        points,
        width,
        height,
        PlotKind::Scatter,
        style.validate()?,
        Some(labels.validate()?),
    )
}

/// Render a line chart with visible title and scientific axis labels.
pub fn line_svg_labeled(
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    style: SeriesStyle,
    labels: FigureLabels<'_>,
) -> Result<String> {
    if points.len() < 2 {
        return Err(Error::input("A line chart requires at least two points"));
    }
    plot_svg(
        points,
        width,
        height,
        PlotKind::Line,
        style.validate()?,
        Some(labels.validate()?),
    )
}

/// Render multiple series on shared axes with an accessible legend and redundant encodings.
///
/// Each entry in the legend shows the series marker and color. Line figures also
/// show the dash pattern and markers on the plotted line. The layout reserves
/// space for the legend and rejects figures too small to display it safely.
pub fn line_series_svg_labeled(
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
) -> Result<String> {
    multi_series_svg(
        series,
        width,
        height,
        PlotKind::Line,
        labels.validate()?,
        FigureConfig::default(),
    )
}

/// Render multi-series lines with explicit, reproducible axis and legend controls.
pub fn line_series_svg_configured(
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<String> {
    multi_series_svg(
        series,
        width,
        height,
        PlotKind::Line,
        labels.validate()?,
        config.validate()?,
    )
}

/// Render multiple scatter series on shared axes with an accessible legend.
pub fn scatter_series_svg_labeled(
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
) -> Result<String> {
    multi_series_svg(
        series,
        width,
        height,
        PlotKind::Scatter,
        labels.validate()?,
        FigureConfig::default(),
    )
}

/// Render multi-series scatter data with explicit, reproducible axis controls.
pub fn scatter_series_svg_configured(
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<String> {
    multi_series_svg(
        series,
        width,
        height,
        PlotKind::Scatter,
        labels.validate()?,
        config.validate()?,
    )
}

/// Render a scatter plot with a quantitative palette and visible scalar colorbar.
///
/// Quantitative values are mapped linearly across the selected sequential or
/// diverging palette. When limits are omitted, finite data bounds are used. Set
/// both limits to share a comparable scale across figures; out-of-range values
/// are clipped to the corresponding end color. The SVG includes a title and
/// textual description of the mapping for assistive technologies.
pub fn color_mapped_scatter_svg(
    points: &[ColorMappedPoint],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
    axes: ColorMappedScatterConfig,
    colorbar: ColorbarConfig<'_>,
) -> Result<String> {
    if points.is_empty()
        || points.len() > MAX_SERIES_POINTS
        || !(400..=4000).contains(&width)
        || !(200..=4000).contains(&height)
    {
        return Err(Error::input(
            "Invalid scalar scatter point count or dimensions (points 1..=10,000, width 400..=4000, height 200..=4000)",
        ));
    }
    if colorbar.palette.kind() == PaletteKind::Qualitative {
        return Err(Error::input(
            "Scalar colorbars require a sequential or diverging palette",
        ));
    }
    let valid_center = match colorbar.palette.kind() {
        PaletteKind::Sequential => colorbar.center.is_none(),
        PaletteKind::Diverging => colorbar.center.is_some_and(|center| center.is_finite()),
        PaletteKind::Qualitative => false,
    };
    if !valid_center {
        return Err(Error::input(
            "Sequential palettes do not take a center; diverging palettes require a finite meaningful center",
        ));
    }
    if !(2..=12).contains(&colorbar.tick_count) {
        return Err(Error::input("Colorbar tick count must be in 2..=12"));
    }
    validate_tick_format(colorbar.tick_format)?;
    let labels = labels.validate()?;
    validate_printable_label(colorbar.label, "Colorbar label")?;
    let axes_config = FigureConfig {
        x_scale: axes.x_scale,
        y_scale: axes.y_scale,
        tick_count: axes.axis_tick_count,
        tick_format: axes.axis_tick_format,
        show_legend: false,
    }
    .validate()?;

    let (mut xmin, mut xmax, mut ymin, mut ymax) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    let (mut value_min, mut value_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for point in points {
        if !point.x.is_finite() || !point.y.is_finite() || !point.value.is_finite() {
            return Err(Error::input(
                "Scalar scatter coordinates and values must be finite",
            ));
        }
        axis_transform(point.x, axes.x_scale)?;
        axis_transform(point.y, axes.y_scale)?;
        xmin = xmin.min(point.x);
        xmax = xmax.max(point.x);
        ymin = ymin.min(point.y);
        ymax = ymax.max(point.y);
        value_min = value_min.min(point.value);
        value_max = value_max.max(point.value);
    }
    let (color_min, color_max) = match (colorbar.minimum, colorbar.maximum) {
        (Some(minimum), Some(maximum))
            if minimum.is_finite() && maximum.is_finite() && minimum < maximum =>
        {
            (minimum, maximum)
        }
        (None, None) if value_min < value_max => (value_min, value_max),
        (None, None) => {
            let padding = (value_min.abs() * 0.05).max(1.0);
            (value_min - padding, value_max + padding)
        }
        _ => {
            return Err(Error::input(
                "Colorbar limits must be finite, increasing, and supplied together",
            ));
        }
    };
    if !(color_max - color_min).is_finite() {
        return Err(Error::input("Colorbar range is too large"));
    }
    if colorbar
        .center
        .is_some_and(|center| center <= color_min || center >= color_max)
    {
        return Err(Error::input(
            "Diverging palette center must lie strictly between colorbar limits",
        ));
    }

    let x_range = axis_bounds(xmin, xmax, axes.x_scale)?;
    let y_range = axis_bounds(ymin, ymax, axes.y_scale)?;
    if !(x_range.1 - x_range.0).is_finite() || !(y_range.1 - y_range.0).is_finite() {
        return Err(Error::input("Axis transformed range is too large"));
    }
    let (w, h) = (width as f64, height as f64);
    let plot_right = w - 132.0;
    let plot_bottom = h - MULTI_BOTTOM;
    let plot_width = plot_right - MULTI_LEFT;
    let plot_height = plot_bottom - MULTI_TOP;
    if plot_width < 100.0 || plot_height < 80.0 {
        return Err(Error::input(
            "Figure is too small for axes and a scalar colorbar",
        ));
    }
    if colorbar.label.chars().count() as f64 * 6.5 > plot_height - 8.0 {
        return Err(Error::input(
            "Colorbar label is too long for the selected figure height",
        ));
    }

    let title = escape_xml(labels.title);
    let x_axis = escape_xml(labels.x_axis);
    let y_axis = escape_xml(labels.y_axis);
    let value_label = escape_xml(colorbar.label);
    let center_description = colorbar.center.map_or_else(String::new, |center| {
        format!(
            "; diverging midpoint at {}",
            format_tick(center, colorbar.tick_format)
        )
    });
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img"><title>{title}</title><desc>{title}; X axis: {x_axis}; Y axis: {y_axis}; point color encodes {value_label} using the {} palette from {} to {}{}.</desc><rect width="100%" height="100%" fill="white"/><g stroke="black" fill="none"><path d="M {MULTI_LEFT} {MULTI_TOP} V {plot_bottom} H {plot_right}"/></g>"#,
        escape_xml(colorbar.palette.name()),
        format_tick(color_min, colorbar.tick_format),
        format_tick(color_max, colorbar.tick_format),
        escape_xml(&center_description),
    );
    let _ = write!(
        svg,
        r#"<g fill="black" font-family="sans-serif"><text x="{}" y="22" text-anchor="middle" font-size="14">{title}</text>"#,
        (MULTI_LEFT + plot_right) / 2.0
    );
    for point in points {
        let x = axis_transform(point.x, axes.x_scale)?;
        let y = axis_transform(point.y, axes.y_scale)?;
        let px = MULTI_LEFT + (x - x_range.0) / (x_range.1 - x_range.0) * plot_width;
        let py = plot_bottom - (y - y_range.0) / (y_range.1 - y_range.0) * plot_height;
        let normalized = match colorbar.center {
            Some(center) if point.value <= center => {
                0.5 * ((point.value - color_min) / (center - color_min))
            }
            Some(center) => 0.5 + 0.5 * ((point.value - center) / (color_max - center)),
            None => (point.value - color_min) / (color_max - color_min),
        }
        .clamp(0.0, 1.0);
        let [red, green, blue] = colorbar.palette.sample_continuous_rgb(normalized)?;
        let color = format!("#{red:02X}{green:02X}{blue:02X}");
        let _ = write!(
            svg,
            r##"<circle cx="{px:.3}" cy="{py:.3}" r="3.5" fill="{color}" stroke="#222222" stroke-width="0.6"/>"##
        );
    }
    write_axis_ticks(
        &mut svg,
        x_range,
        y_range,
        axes_config,
        plot_right,
        plot_bottom,
    )?;
    let _ = write!(
        svg,
        r#"<text x="{}" y="{}" text-anchor="middle" font-size="12">{x_axis}</text><text x="16" y="{}" transform="rotate(-90 16 {})" text-anchor="middle" font-size="12">{y_axis}</text></g>"#,
        (MULTI_LEFT + plot_right) / 2.0,
        h - 10.0,
        (MULTI_TOP + plot_bottom) / 2.0,
        (MULTI_TOP + plot_bottom) / 2.0
    );
    write_scalar_colorbar(
        &mut svg,
        colorbar,
        color_min,
        color_max,
        plot_right + 24.0,
        MULTI_TOP,
        plot_height,
    )?;
    svg.push_str("</svg>");
    Ok(svg)
}

/// Export a scalar-color scatter plot to a new SVG path without overwriting.
pub fn export_color_mapped_scatter_svg(
    path: &Path,
    points: &[ColorMappedPoint],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
    axes: ColorMappedScatterConfig,
    colorbar: ColorbarConfig<'_>,
) -> Result<()> {
    write_bytes(
        path,
        color_mapped_scatter_svg(points, width, height, labels, axes, colorbar)?.as_bytes(),
    )
}

fn write_scalar_colorbar(
    svg: &mut String,
    config: ColorbarConfig<'_>,
    minimum: f64,
    maximum: f64,
    x: f64,
    y: f64,
    height: f64,
) -> Result<()> {
    if !(2..=12).contains(&config.tick_count) {
        return Err(Error::input("Colorbar tick count must be in 2..=12"));
    }
    validate_tick_format(config.tick_format)?;
    const COLORBAR_STEPS: usize = 64;
    const BAR_WIDTH: f64 = 16.0;
    let _ = write!(
        svg,
        r#"<g role="group" aria-label="{} colorbar for {} palette" font-family="sans-serif" fill="black" stroke="black">"#,
        escape_xml(config.label),
        escape_xml(config.palette.name())
    );
    for step in 0..COLORBAR_STEPS {
        let fraction = (step as f64 + 0.5) / COLORBAR_STEPS as f64;
        let [red, green, blue] = config.palette.sample_continuous_rgb(1.0 - fraction)?;
        let color = format!("#{red:02X}{green:02X}{blue:02X}");
        let top = y + step as f64 / COLORBAR_STEPS as f64 * height;
        let next = y + (step + 1) as f64 / COLORBAR_STEPS as f64 * height;
        let _ = write!(
            svg,
            r#"<rect x="{x:.3}" y="{top:.3}" width="{BAR_WIDTH}" height="{:.3}" fill="{color}" stroke="none"/>"#,
            next - top + 0.1
        );
    }
    let _ = write!(
        svg,
        r#"<rect x="{x:.3}" y="{y:.3}" width="{BAR_WIDTH}" height="{height:.3}" fill="none" stroke="black"/>"#
    );
    let intervals = f64::from(config.tick_count - 1);
    let mut tick_positions = (0..config.tick_count)
        .map(|tick| f64::from(tick) / intervals)
        .collect::<Vec<_>>();
    if config.center.is_some() {
        tick_positions.push(0.5);
        tick_positions.sort_by(f64::total_cmp);
        tick_positions.dedup_by(|left, right| (*left - *right).abs() < f64::EPSILON);
    }
    if height / (tick_positions.len().saturating_sub(1) as f64) < 12.0 {
        return Err(Error::input(
            "Too many colorbar ticks for this figure height; reduce tick count or increase height",
        ));
    }
    for fraction in tick_positions {
        let tick_y = y + (1.0 - fraction) * height;
        let value = match config.center {
            Some(center) if fraction <= 0.5 => minimum + fraction * 2.0 * (center - minimum),
            Some(center) => center + (fraction - 0.5) * 2.0 * (maximum - center),
            None => minimum + fraction * (maximum - minimum),
        };
        let formatted = format_tick(value, config.tick_format);
        if formatted.chars().count() > 12 {
            return Err(Error::input(
                "Colorbar tick labels are too wide; choose scientific notation or fewer decimals",
            ));
        }
        let label = escape_xml(&formatted);
        let _ = write!(
            svg,
            r#"<path d="M {} {tick_y:.3} h 4"/><text x="{}" y="{:.3}" stroke="none" font-size="10">{label}</text>"#,
            x + BAR_WIDTH,
            x + BAR_WIDTH + 7.0,
            tick_y + 3.0
        );
    }
    let label_y = y + height / 2.0;
    let _ = write!(
        svg,
        r#"<text x="{}" y="{label_y:.3}" transform="rotate(-90 {} {label_y:.3})" text-anchor="middle" stroke="none" font-size="11">{}</text></g>"#,
        x + BAR_WIDTH + 56.0,
        x + BAR_WIDTH + 56.0,
        escape_xml(config.label)
    );
    Ok(())
}

/// Export configured multi-series lines to a new SVG path without overwriting.
pub fn export_line_series_svg_configured(
    path: &Path,
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<()> {
    write_bytes(
        path,
        line_series_svg_configured(series, width, height, labels, config)?.as_bytes(),
    )
}

/// Export configured multi-series scatter data to a new SVG path.
pub fn export_scatter_series_svg_configured(
    path: &Path,
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<()> {
    write_bytes(
        path,
        scatter_series_svg_configured(series, width, height, labels, config)?.as_bytes(),
    )
}

/// Render point estimates and vertical uncertainty intervals on shared axes.
/// Bounds participate in autoscaling, and every estimate must lie within its
/// finite interval. Error bars use color and marker together for accessibility.
pub fn error_bar_series_svg_labeled(
    series: &[ErrorBarSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
) -> Result<String> {
    if series.is_empty()
        || series.len() > MAX_FIGURE_SERIES
        || !(400..=4000).contains(&width)
        || !(200..=4000).contains(&height)
    {
        return Err(Error::input("Invalid error-bar figure count or dimensions"));
    }
    let mut point_count = 0usize;
    let (mut xmin, mut xmax, mut ymin, mut ymax) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for (index, entry) in series.iter().enumerate() {
        if entry.label.is_empty()
            || entry.label.chars().count() > 80
            || entry.label.chars().any(char::is_control)
            || series[..index]
                .iter()
                .any(|prior| prior.label == entry.label)
            || entry.points.is_empty()
        {
            return Err(Error::input(
                "Each error-bar series needs a unique printable label and points",
            ));
        }
        entry.style.validate()?;
        point_count = point_count
            .checked_add(entry.points.len())
            .filter(|&count| count <= MAX_SERIES_POINTS)
            .ok_or_else(|| Error::input("Error-bar figure exceeds 10,000 total points"))?;
        for point in entry.points {
            if !point.x.is_finite()
                || !point.estimate.is_finite()
                || !point.lower.is_finite()
                || !point.upper.is_finite()
                || point.lower > point.estimate
                || point.estimate > point.upper
            {
                return Err(Error::input(
                    "Error-bar values must be finite and contain each estimate",
                ));
            }
            xmin = xmin.min(point.x);
            xmax = xmax.max(point.x);
            ymin = ymin.min(point.lower);
            ymax = ymax.max(point.upper);
        }
    }
    if xmin == xmax || ymin == ymax || !(xmax - xmin).is_finite() || !(ymax - ymin).is_finite() {
        return Err(Error::input(
            "Error-bar axes need nonconstant finite ranges",
        ));
    }
    let labels = labels.validate()?;
    let (w, h) = (f64::from(width), f64::from(height));
    let plot_right = w - MULTI_RIGHT;
    let plot_bottom = h - MULTI_BOTTOM;
    let plot_width = plot_right - MULTI_LEFT;
    let plot_height = plot_bottom - MULTI_TOP;
    if plot_width < 100.0 || plot_height < series.len() as f64 * MULTI_LEGEND_ROW {
        return Err(Error::input(
            "Figure is too small for axes and error-bar legend",
        ));
    }
    let title = escape_xml(labels.title);
    let x_axis = escape_xml(labels.x_axis);
    let y_axis = escape_xml(labels.y_axis);
    let description = series
        .iter()
        .map(|entry| escape_xml(entry.label))
        .collect::<Vec<_>>()
        .join(", ");
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img"><title>{title}</title><desc>{title}; X axis: {x_axis}; Y axis: {y_axis}; Series: {description}; vertical bars show supplied lower and upper bounds</desc><rect width="100%" height="100%" fill="white"/><g stroke="black" fill="none"><path d="M {MULTI_LEFT} {MULTI_TOP} V {plot_bottom} H {plot_right}"/></g>"#
    );
    let _ = write!(
        svg,
        r#"<g fill="black" font-family="sans-serif"><text x="{}" y="22" text-anchor="middle" font-size="14">{title}</text>"#,
        (MULTI_LEFT + plot_right) / 2.0
    );
    const CAP: f64 = 4.0;
    for entry in series {
        for point in entry.points {
            let px = MULTI_LEFT + (point.x - xmin) / (xmax - xmin) * plot_width;
            let y_px = |value: f64| plot_bottom - (value - ymin) / (ymax - ymin) * plot_height;
            let low = y_px(point.lower);
            let high = y_px(point.upper);
            let estimate = y_px(point.estimate);
            let _ = write!(
                svg,
                r#"<g stroke="{}" fill="none" stroke-width="1.5"><path d="M {px:.3} {high:.3} V {low:.3} M {:.3} {high:.3} H {:.3} M {:.3} {low:.3} H {:.3}"/></g>"#,
                entry.style.color,
                px - CAP,
                px + CAP,
                px - CAP,
                px + CAP
            );
            write_marker(
                &mut svg,
                entry.style.marker,
                px,
                estimate,
                3.0,
                entry.style.color,
            );
        }
    }
    let _ = write!(
        svg,
        r#"<text x="{MULTI_LEFT}" y="{}">{xmin:.4}</text><text x="{plot_right}" y="{}" text-anchor="end">{xmax:.4}</text><text x="{}" y="{}" text-anchor="end">{ymax:.4}</text><text x="{}" y="{}" text-anchor="end">{ymin:.4}</text>"#,
        h - 44.0,
        h - 44.0,
        MULTI_LEFT - 8.0,
        MULTI_TOP + 4.0,
        MULTI_LEFT - 8.0,
        plot_bottom
    );
    let _ = write!(
        svg,
        r#"<text x="{}" y="{}" text-anchor="middle" font-size="12">{x_axis}</text><text x="16" y="{}" transform="rotate(-90 16 {})" text-anchor="middle" font-size="12">{y_axis}</text></g>"#,
        (MULTI_LEFT + plot_right) / 2.0,
        h - 10.0,
        (MULTI_TOP + plot_bottom) / 2.0,
        (MULTI_TOP + plot_bottom) / 2.0
    );
    let legend_x = plot_right + 14.0;
    svg.push_str(r#"<g role="group" aria-label="Legend" fill="black" font-family="sans-serif" font-size="11">"#);
    for (index, entry) in series.iter().enumerate() {
        let y = MULTI_TOP + 13.0 + index as f64 * MULTI_LEGEND_ROW;
        write_marker(
            &mut svg,
            entry.style.marker,
            legend_x + 8.0,
            y - 4.0,
            3.0,
            entry.style.color,
        );
        let label = escape_xml(entry.label);
        let _ = write!(
            svg,
            r#"<path d="M {legend_x} {line_top} V {line_bottom}" fill="none" stroke="{}"/><text x="{}" y="{y}">{label}</text>"#,
            entry.style.color,
            legend_x + 24.0,
            line_top = y - 10.0,
            line_bottom = y + 2.0
        );
    }
    svg.push_str("</g></svg>");
    Ok(svg)
}

/// Render estimate intervals using the shared, validated axis and tick controls.
/// Both supplied bounds participate in autoscaling. Log axes require all x,
/// estimate, lower, and upper values to be strictly positive.
pub fn error_bar_series_svg_configured(
    series: &[ErrorBarSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<String> {
    let config = config.validate()?;
    if series.is_empty()
        || series.len() > MAX_FIGURE_SERIES
        || !(400..=4000).contains(&width)
        || !(200..=4000).contains(&height)
    {
        return Err(Error::input("Invalid error-bar figure count or dimensions"));
    }
    let mut point_count = 0usize;
    let (mut xmin, mut xmax, mut ymin, mut ymax) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for (index, entry) in series.iter().enumerate() {
        if entry.label.is_empty()
            || entry.label.chars().count() > 80
            || entry.label.chars().any(char::is_control)
            || series[..index]
                .iter()
                .any(|prior| prior.label == entry.label)
            || entry.points.is_empty()
        {
            return Err(Error::input(
                "Each error-bar series needs a unique printable label and points",
            ));
        }
        entry.style.validate()?;
        point_count = point_count
            .checked_add(entry.points.len())
            .filter(|&count| count <= MAX_SERIES_POINTS)
            .ok_or_else(|| Error::input("Error-bar figure exceeds 10,000 total points"))?;
        for point in entry.points {
            if !point.x.is_finite()
                || !point.estimate.is_finite()
                || !point.lower.is_finite()
                || !point.upper.is_finite()
                || point.lower > point.estimate
                || point.estimate > point.upper
            {
                return Err(Error::input(
                    "Error-bar values must be finite and contain each estimate",
                ));
            }
            axis_transform(point.x, config.x_scale)?;
            axis_transform(point.estimate, config.y_scale)?;
            axis_transform(point.lower, config.y_scale)?;
            axis_transform(point.upper, config.y_scale)?;
            xmin = xmin.min(point.x);
            xmax = xmax.max(point.x);
            ymin = ymin.min(point.lower);
            ymax = ymax.max(point.upper);
        }
    }
    if xmin == xmax || ymin == ymax || !(xmax - xmin).is_finite() || !(ymax - ymin).is_finite() {
        return Err(Error::input(
            "Error-bar axes need nonconstant finite ranges",
        ));
    }
    let labels = labels.validate()?;
    let x_axis_min = axis_transform(xmin, config.x_scale)?;
    let x_axis_max = axis_transform(xmax, config.x_scale)?;
    let (y_axis_min, y_axis_max) = axis_bounds(ymin, ymax, config.y_scale)?;
    if x_axis_min == x_axis_max {
        return Err(Error::input(
            "Error-bar axes need nonconstant finite ranges",
        ));
    }
    if !(x_axis_max - x_axis_min).is_finite() || !(y_axis_max - y_axis_min).is_finite() {
        return Err(Error::input(
            "Error-bar transformed axis range is too large",
        ));
    }
    let (w, h) = (f64::from(width), f64::from(height));
    let right_margin = if config.show_legend {
        MULTI_RIGHT
    } else {
        24.0
    };
    let plot_right = w - right_margin;
    let plot_bottom = h - MULTI_BOTTOM;
    let plot_width = plot_right - MULTI_LEFT;
    let plot_height = plot_bottom - MULTI_TOP;
    if plot_width < 100.0
        || config.show_legend && plot_height < series.len() as f64 * MULTI_LEGEND_ROW
    {
        return Err(Error::input(
            "Figure is too small for axes and error-bar legend",
        ));
    }
    let title = escape_xml(labels.title);
    let x_axis = escape_xml(labels.x_axis);
    let y_axis = escape_xml(labels.y_axis);
    let description = series
        .iter()
        .map(|entry| escape_xml(entry.label))
        .collect::<Vec<_>>()
        .join(", ");
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img"><title>{title}</title><desc>{title}; X axis: {x_axis}; Y axis: {y_axis}; Series: {description}; vertical bars show supplied lower and upper bounds</desc><rect width="100%" height="100%" fill="white"/><g stroke="black" fill="none"><path d="M {MULTI_LEFT} {MULTI_TOP} V {plot_bottom} H {plot_right}"/></g>"#
    );
    let _ = write!(
        svg,
        r#"<g fill="black" font-family="sans-serif"><text x="{}" y="22" text-anchor="middle" font-size="14">{title}</text>"#,
        (MULTI_LEFT + plot_right) / 2.0
    );
    const CAP: f64 = 4.0;
    for entry in series {
        for point in entry.points {
            let x = axis_transform(point.x, config.x_scale)?;
            let lower = axis_transform(point.lower, config.y_scale)?;
            let upper = axis_transform(point.upper, config.y_scale)?;
            let estimate_value = axis_transform(point.estimate, config.y_scale)?;
            let px = MULTI_LEFT + (x - x_axis_min) / (x_axis_max - x_axis_min) * plot_width;
            let y_px = |value: f64| {
                plot_bottom - (value - y_axis_min) / (y_axis_max - y_axis_min) * plot_height
            };
            let low = y_px(lower);
            let high = y_px(upper);
            let estimate = y_px(estimate_value);
            let _ = write!(
                svg,
                r#"<g stroke="{}" fill="none" stroke-width="1.5"><path d="M {px:.3} {high:.3} V {low:.3} M {:.3} {high:.3} H {:.3} M {:.3} {low:.3} H {:.3}"/></g>"#,
                entry.style.color,
                px - CAP,
                px + CAP,
                px - CAP,
                px + CAP
            );
            write_marker(
                &mut svg,
                entry.style.marker,
                px,
                estimate,
                3.0,
                entry.style.color,
            );
        }
    }
    write_axis_ticks(
        &mut svg,
        (x_axis_min, x_axis_max),
        (y_axis_min, y_axis_max),
        config,
        plot_right,
        plot_bottom,
    )?;
    let _ = write!(
        svg,
        r#"<text x="{}" y="{}" text-anchor="middle" font-size="12">{x_axis}</text><text x="16" y="{}" transform="rotate(-90 16 {})" text-anchor="middle" font-size="12">{y_axis}</text></g>"#,
        (MULTI_LEFT + plot_right) / 2.0,
        h - 10.0,
        (MULTI_TOP + plot_bottom) / 2.0,
        (MULTI_TOP + plot_bottom) / 2.0
    );
    if config.show_legend {
        let legend_x = plot_right + 14.0;
        svg.push_str(r#"<g role="group" aria-label="Legend" fill="black" font-family="sans-serif" font-size="11">"#);
        for (index, entry) in series.iter().enumerate() {
            let y = MULTI_TOP + 13.0 + index as f64 * MULTI_LEGEND_ROW;
            write_marker(
                &mut svg,
                entry.style.marker,
                legend_x + 8.0,
                y - 4.0,
                3.0,
                entry.style.color,
            );
            let label = escape_xml(entry.label);
            let _ = write!(
                svg,
                r#"<path d="M {legend_x} {line_top} V {line_bottom}" fill="none" stroke="{}"/><text x="{}" y="{y}">{label}</text>"#,
                entry.style.color,
                legend_x + 24.0,
                line_top = y - 10.0,
                line_bottom = y + 2.0
            );
        }
        svg.push_str("</g></svg>");
    } else {
        svg.push_str("</svg>");
    }
    Ok(svg)
}

/// Export configured uncertainty intervals to a new SVG without overwriting.
pub fn export_error_bar_series_svg_configured(
    path: &Path,
    series: &[ErrorBarSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<()> {
    write_bytes(
        path,
        error_bar_series_svg_configured(series, width, height, labels, config)?.as_bytes(),
    )
}

/// Export a labeled scatter figure to a new SVG path without overwriting an existing file.
pub fn export_scatter_svg_labeled(
    path: &Path,
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    style: SeriesStyle,
    labels: FigureLabels<'_>,
) -> Result<()> {
    write_bytes(
        path,
        scatter_svg_labeled(points, width, height, style, labels)?.as_bytes(),
    )
}

/// Export a labeled line figure to a new SVG path without overwriting an existing file.
pub fn export_line_svg_labeled(
    path: &Path,
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    style: SeriesStyle,
    labels: FigureLabels<'_>,
) -> Result<()> {
    write_bytes(
        path,
        line_svg_labeled(points, width, height, style, labels)?.as_bytes(),
    )
}

/// Export labeled multi-series line SVG to a new path without overwriting a file.
pub fn export_line_series_svg_labeled(
    path: &Path,
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
) -> Result<()> {
    write_bytes(
        path,
        line_series_svg_labeled(series, width, height, labels)?.as_bytes(),
    )
}

/// Export labeled multi-series scatter SVG to a new path without overwriting a file.
pub fn export_scatter_series_svg_labeled(
    path: &Path,
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
) -> Result<()> {
    write_bytes(
        path,
        scatter_series_svg_labeled(series, width, height, labels)?.as_bytes(),
    )
}

/// Export uncertainty intervals to a new labeled SVG without overwriting files.
pub fn export_error_bar_series_svg_labeled(
    path: &Path,
    series: &[ErrorBarSeries<'_>],
    width: u32,
    height: u32,
    labels: FigureLabels<'_>,
) -> Result<()> {
    write_bytes(
        path,
        error_bar_series_svg_labeled(series, width, height, labels)?.as_bytes(),
    )
}

/// Render a labeled scatter figure to a vector PDF buffer at physical page
/// dimensions. Its SVG input is produced by the same renderer as SVG export.
#[cfg(feature = "figure-pdf")]
pub fn scatter_pdf(
    points: &[(f64, f64)],
    dimensions: FigureDimensions,
    style: SeriesStyle,
    labels: FigureLabels<'_>,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = scatter_svg_labeled(points, width, height, style, labels)?;
    svg_to_pdf(&svg)
}

/// Render a labeled line figure to a vector PDF buffer at physical page
/// dimensions. Its SVG input is produced by the same renderer as SVG export.
#[cfg(feature = "figure-pdf")]
pub fn line_pdf(
    points: &[(f64, f64)],
    dimensions: FigureDimensions,
    style: SeriesStyle,
    labels: FigureLabels<'_>,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = line_svg_labeled(points, width, height, style, labels)?;
    svg_to_pdf(&svg)
}

/// Render a labeled multi-series line figure to a vector PDF buffer.
#[cfg(feature = "figure-pdf")]
pub fn line_series_pdf(
    series: &[FigureSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = line_series_svg_labeled(series, width, height, labels)?;
    svg_to_pdf(&svg)
}

/// Render configured multi-series lines to vector PDF at physical dimensions.
#[cfg(feature = "figure-pdf")]
pub fn line_series_pdf_configured(
    series: &[FigureSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = line_series_svg_configured(series, width, height, labels, config)?;
    svg_to_pdf(&svg)
}

/// Render configured multi-series scatter data to vector PDF at physical dimensions.
#[cfg(feature = "figure-pdf")]
pub fn scatter_series_pdf_configured(
    series: &[FigureSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = scatter_series_svg_configured(series, width, height, labels, config)?;
    svg_to_pdf(&svg)
}

/// Export configured multi-series lines to a new vector PDF path.
#[cfg(feature = "figure-pdf")]
pub fn export_line_series_pdf_configured(
    path: &Path,
    series: &[FigureSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<()> {
    write_bytes(
        path,
        &line_series_pdf_configured(series, dimensions, labels, config)?,
    )
}

/// Export configured multi-series scatter data to a new vector PDF path.
#[cfg(feature = "figure-pdf")]
pub fn export_scatter_series_pdf_configured(
    path: &Path,
    series: &[FigureSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<()> {
    write_bytes(
        path,
        &scatter_series_pdf_configured(series, dimensions, labels, config)?,
    )
}

/// Render a labeled multi-series scatter figure to a vector PDF buffer.
#[cfg(feature = "figure-pdf")]
pub fn scatter_series_pdf(
    series: &[FigureSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = scatter_series_svg_labeled(series, width, height, labels)?;
    svg_to_pdf(&svg)
}

/// Render a scalar-color scatter plot as vector PDF at physical dimensions.
#[cfg(feature = "figure-pdf")]
pub fn color_mapped_scatter_pdf(
    points: &[ColorMappedPoint],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
    axes: ColorMappedScatterConfig,
    colorbar: ColorbarConfig<'_>,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = color_mapped_scatter_svg(points, width, height, labels, axes, colorbar)?;
    svg_to_pdf(&svg)
}

/// Export a scalar-color scatter plot as a new vector PDF path.
#[cfg(feature = "figure-pdf")]
pub fn export_color_mapped_scatter_pdf(
    path: &Path,
    points: &[ColorMappedPoint],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
    axes: ColorMappedScatterConfig,
    colorbar: ColorbarConfig<'_>,
) -> Result<()> {
    write_bytes(
        path,
        &color_mapped_scatter_pdf(points, dimensions, labels, axes, colorbar)?,
    )
}

/// Render labeled uncertainty intervals as vector PDF at physical dimensions.
#[cfg(feature = "figure-pdf")]
pub fn error_bar_series_pdf(
    series: &[ErrorBarSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = error_bar_series_svg_labeled(series, width, height, labels)?;
    svg_to_pdf(&svg)
}

/// Render configured uncertainty intervals as vector PDF at physical dimensions.
#[cfg(feature = "figure-pdf")]
pub fn error_bar_series_pdf_configured(
    series: &[ErrorBarSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<Vec<u8>> {
    let (width, height) = dimensions.css_pixels()?;
    let svg = error_bar_series_svg_configured(series, width, height, labels, config)?;
    svg_to_pdf(&svg)
}

/// Export a labeled multi-series line figure as a new vector PDF file.
#[cfg(feature = "figure-pdf")]
pub fn export_line_series_pdf(
    path: &Path,
    series: &[FigureSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
) -> Result<()> {
    write_bytes(path, &line_series_pdf(series, dimensions, labels)?)
}

/// Export a labeled multi-series scatter figure as a new vector PDF file.
#[cfg(feature = "figure-pdf")]
pub fn export_scatter_series_pdf(
    path: &Path,
    series: &[FigureSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
) -> Result<()> {
    write_bytes(path, &scatter_series_pdf(series, dimensions, labels)?)
}

/// Export labeled uncertainty intervals as a new vector PDF file.
#[cfg(feature = "figure-pdf")]
pub fn export_error_bar_series_pdf(
    path: &Path,
    series: &[ErrorBarSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
) -> Result<()> {
    write_bytes(path, &error_bar_series_pdf(series, dimensions, labels)?)
}

/// Export configured uncertainty intervals as a new vector PDF file.
#[cfg(feature = "figure-pdf")]
pub fn export_error_bar_series_pdf_configured(
    path: &Path,
    series: &[ErrorBarSeries<'_>],
    dimensions: FigureDimensions,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<()> {
    write_bytes(
        path,
        &error_bar_series_pdf_configured(series, dimensions, labels, config)?,
    )
}

#[cfg(feature = "figure-pdf")]
fn svg_to_pdf(svg: &str) -> Result<Vec<u8>> {
    let mut options = svg2pdf::usvg::Options::default();
    options.fontdb_mut().load_system_fonts();
    const FONT_PREFERENCE: &[&str] = &[
        "Arial",
        "Liberation Sans",
        "DejaVu Sans",
        "Noto Sans",
        "Segoe UI",
        "Helvetica",
    ];
    let faces = options.fontdb.faces().collect::<Vec<_>>();
    let font_family = FONT_PREFERENCE
        .iter()
        .find_map(|preferred| {
            faces.iter().find_map(|face| {
                face.families
                    .iter()
                    .find(|(family, _)| family.eq_ignore_ascii_case(preferred))
                    .map(|(family, _)| family.as_str())
            })
        })
        .or_else(|| {
            faces
                .iter()
                .find_map(|face| face.families.first().map(|(family, _)| family.as_str()))
        })
        .filter(|family| {
            !family.is_empty()
                && family.chars().count() <= 128
                && !family.chars().any(char::is_control)
        })
        .ok_or_else(|| Error::engine("PDF figure export requires an installed system font"))?;
    let escaped_family = escape_xml_attribute(font_family);
    let svg = svg.replace(
        "font-family=\"sans-serif\"",
        &format!("font-family=\"{escaped_family}\""),
    );
    let tree = svg2pdf::usvg::Tree::from_str(&svg, &options).map_err(|error| {
        Error::engine(format!(
            "Could not prepare the scientific figure for PDF export: {error}"
        ))
    })?;
    // Convert labels to vector outlines. The PDF remains font-independent and
    // does not embed host font files; labels may reflect the host's font metrics.
    svg2pdf::to_pdf(
        &tree,
        svg2pdf::ConversionOptions {
            embed_text: false,
            ..svg2pdf::ConversionOptions::default()
        },
        svg2pdf::PageOptions { dpi: 96.0 },
    )
    .map_err(|error| {
        Error::engine(format!(
            "Could not convert the scientific figure to PDF: {error}"
        ))
    })
}

#[cfg(feature = "figure-pdf")]
fn escape_xml_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

enum PlotKind {
    Scatter,
    Line,
}

const MULTI_LEFT: f64 = 72.0;
const MULTI_TOP: f64 = 40.0;
const MULTI_RIGHT: f64 = 222.0;
const MULTI_BOTTOM: f64 = 66.0;
const MULTI_LEGEND_ROW: f64 = 18.0;
const MAX_FIGURE_SERIES: usize = 12;
const MAX_SERIES_POINTS: usize = 10000;

fn multi_series_svg(
    series: &[FigureSeries<'_>],
    width: u32,
    height: u32,
    kind: PlotKind,
    labels: FigureLabels<'_>,
    config: FigureConfig,
) -> Result<String> {
    let config = config.validate()?;
    if series.is_empty()
        || series.len() > MAX_FIGURE_SERIES
        || !(400..=4000).contains(&width)
        || !(200..=4000).contains(&height)
    {
        return Err(Error::input(
            "Invalid multi-series figure count or dimensions (series 1..=12, width 400..=4000, height 200..=4000)",
        ));
    }
    let mut point_count = 0usize;
    let (mut xmin, mut xmax, mut ymin, mut ymax) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for (index, entry) in series.iter().enumerate() {
        if entry.label.is_empty()
            || entry.label.chars().count() > 80
            || entry.label.chars().any(char::is_control)
            || series[..index]
                .iter()
                .any(|prior| prior.label == entry.label)
            || entry.points.is_empty()
            || (matches!(kind, PlotKind::Line) && entry.points.len() < 2)
        {
            return Err(Error::input(
                "Each figure series needs a printable label and valid points",
            ));
        }
        entry.style.validate()?;
        point_count = point_count
            .checked_add(entry.points.len())
            .filter(|&count| count <= MAX_SERIES_POINTS)
            .ok_or_else(|| Error::input("Multi-series figure exceeds 10,000 total points"))?;
        for &(x, y) in entry.points {
            if !x.is_finite() || !y.is_finite() {
                return Err(Error::input("Figure points must be finite"));
            }
            axis_transform(x, config.x_scale)?;
            axis_transform(y, config.y_scale)?;
            xmin = xmin.min(x);
            xmax = xmax.max(x);
            ymin = ymin.min(y);
            ymax = ymax.max(y);
        }
    }
    if xmin == xmax
        || (ymin == ymax && matches!(kind, PlotKind::Scatter))
        || !(xmax - xmin).is_finite()
        || !(ymax - ymin).is_finite()
    {
        return Err(Error::input("Axes need nonconstant finite ranges"));
    }

    let (w, h) = (width as f64, height as f64);
    let axis_min = axis_transform(xmin, config.x_scale)?;
    let axis_max = axis_transform(xmax, config.x_scale)?;
    let (y_axis_min, y_axis_max) = axis_bounds(ymin, ymax, config.y_scale)?;
    if axis_min == axis_max {
        return Err(Error::input("Axes need nonconstant finite ranges"));
    }
    if !(axis_max - axis_min).is_finite() || !(y_axis_max - y_axis_min).is_finite() {
        return Err(Error::input("Axis transformed range is too large"));
    }
    let right_margin = if config.show_legend {
        MULTI_RIGHT
    } else {
        24.0
    };
    let plot_right = w - right_margin;
    let plot_bottom = h - MULTI_BOTTOM;
    let plot_width = plot_right - MULTI_LEFT;
    let plot_height = plot_bottom - MULTI_TOP;
    if plot_width < 100.0
        || config.show_legend && plot_height < series.len() as f64 * MULTI_LEGEND_ROW
    {
        return Err(Error::input(
            "Figure is too small for its axis labels and series legend",
        ));
    }

    let title = escape_xml(labels.title);
    let x_axis = escape_xml(labels.x_axis);
    let y_axis = escape_xml(labels.y_axis);
    let series_description = series
        .iter()
        .map(|entry| escape_xml(entry.label))
        .collect::<Vec<_>>()
        .join(", ");
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img"><title>{title}</title><desc>{title}; X axis: {x_axis}; Y axis: {y_axis}; Series: {series_description}</desc><rect width="100%" height="100%" fill="white"/><g stroke="black" fill="none"><path d="M {MULTI_LEFT} {MULTI_TOP} V {plot_bottom} H {plot_right}"/></g>"#
    );
    let _ = write!(
        svg,
        r#"<g fill="black" font-family="sans-serif"><text x="{}" y="22" text-anchor="middle" font-size="14">{title}</text>"#,
        (MULTI_LEFT + plot_right) / 2.0
    );

    for entry in series {
        let coordinates = entry
            .points
            .iter()
            .map(|&(x, y)| {
                let transformed_x = axis_transform(x, config.x_scale)?;
                let transformed_y = axis_transform(y, config.y_scale)?;
                let px =
                    MULTI_LEFT + (transformed_x - axis_min) / (axis_max - axis_min) * plot_width;
                let y_fraction = if y_axis_min == y_axis_max {
                    0.5
                } else {
                    (transformed_y - y_axis_min) / (y_axis_max - y_axis_min)
                };
                let py = plot_bottom - y_fraction * plot_height;
                Ok((px, py))
            })
            .collect::<Result<Vec<_>>>()?;
        match kind {
            PlotKind::Scatter => {
                for &(px, py) in &coordinates {
                    write_marker(&mut svg, entry.style.marker, px, py, 3.0, entry.style.color);
                }
            }
            PlotKind::Line => {
                let dash = if entry.style.dashed {
                    " stroke-dasharray=\"7 4\""
                } else {
                    ""
                };
                let _ = write!(
                    svg,
                    r#"<polyline fill="none" stroke="{}" stroke-width="2"{} points=""#,
                    entry.style.color, dash
                );
                for &(px, py) in &coordinates {
                    let _ = write!(svg, " {px:.3},{py:.3}");
                }
                svg.push_str(r#""/>"#);
                for &(px, py) in &coordinates {
                    write_marker(&mut svg, entry.style.marker, px, py, 2.6, entry.style.color);
                }
            }
        }
    }

    write_axis_ticks(
        &mut svg,
        (axis_min, axis_max),
        (y_axis_min, y_axis_max),
        config,
        plot_right,
        plot_bottom,
    )?;
    let _ = write!(
        svg,
        r#"<text x="{}" y="{}" text-anchor="middle" font-size="12">{x_axis}</text><text x="16" y="{}" transform="rotate(-90 16 {})" text-anchor="middle" font-size="12">{y_axis}</text></g>"#,
        (MULTI_LEFT + plot_right) / 2.0,
        h - 10.0,
        (MULTI_TOP + plot_bottom) / 2.0,
        (MULTI_TOP + plot_bottom) / 2.0
    );

    if config.show_legend {
        let legend_x = plot_right + 14.0;
        svg.push_str(r#"<g role="group" aria-label="Legend" fill="black" font-family="sans-serif" font-size="11">"#);
        for (index, entry) in series.iter().enumerate() {
            let y = MULTI_TOP + 13.0 + index as f64 * MULTI_LEGEND_ROW;
            match kind {
                PlotKind::Scatter => {
                    write_marker(
                        &mut svg,
                        entry.style.marker,
                        legend_x + 8.0,
                        y - 4.0,
                        3.0,
                        entry.style.color,
                    );
                }
                PlotKind::Line => {
                    let dash = if entry.style.dashed {
                        " stroke-dasharray=\"7 4\""
                    } else {
                        ""
                    };
                    let _ = write!(
                        svg,
                        r#"<path d="M {legend_x} {y_minus_4} H {line_end}" fill="none" stroke="{}" stroke-width="2"{}/>"#,
                        entry.style.color,
                        dash,
                        y_minus_4 = y - 4.0,
                        line_end = legend_x + 16.0,
                    );
                    write_marker(
                        &mut svg,
                        entry.style.marker,
                        legend_x + 8.0,
                        y - 4.0,
                        2.6,
                        entry.style.color,
                    );
                }
            }
            let label = escape_xml(entry.label);
            let _ = write!(
                svg,
                r#"<text x="{}" y="{y}">{label}</text>"#,
                legend_x + 24.0
            );
        }
        svg.push_str("</g></svg>");
    } else {
        svg.push_str("</svg>");
    }
    Ok(svg)
}

fn axis_transform(value: f64, scale: AxisScale) -> Result<f64> {
    match scale {
        AxisScale::Linear => Ok(value),
        AxisScale::Log10 if value > 0.0 => Ok(value.log10()),
        AxisScale::Log10 => Err(Error::input("Log10 axes require strictly positive values")),
    }
}

fn axis_bounds(minimum: f64, maximum: f64, scale: AxisScale) -> Result<(f64, f64)> {
    let mut minimum = axis_transform(minimum, scale)?;
    let mut maximum = axis_transform(maximum, scale)?;
    if minimum == maximum {
        let padding = match scale {
            AxisScale::Linear => (minimum.abs() * 0.05).max(1.0),
            AxisScale::Log10 => 0.5,
        };
        minimum -= padding;
        maximum += padding;
    }
    if minimum == maximum
        || !minimum.is_finite()
        || !maximum.is_finite()
        || !(maximum - minimum).is_finite()
    {
        return Err(Error::input("Axes need a finite, nonconstant range"));
    }
    Ok((minimum, maximum))
}

fn format_tick(value: f64, format: TickFormat) -> String {
    match format {
        TickFormat::Fixed { decimals } => {
            format!("{value:.precision$}", precision = usize::from(decimals))
        }
        TickFormat::Scientific { significant_digits } => {
            format!(
                "{:.*e}",
                significant_digits.saturating_sub(1) as usize,
                value
            )
        }
    }
}

fn validate_tick_format(format: TickFormat) -> Result<()> {
    match format {
        TickFormat::Fixed { decimals } if decimals <= 8 => Ok(()),
        TickFormat::Scientific { significant_digits } if (1..=8).contains(&significant_digits) => {
            Ok(())
        }
        _ => Err(Error::input("Invalid figure tick precision")),
    }
}

fn write_axis_ticks(
    svg: &mut String,
    x_range: (f64, f64),
    y_range: (f64, f64),
    config: FigureConfig,
    plot_right: f64,
    plot_bottom: f64,
) -> Result<()> {
    let (xmin, xmax) = x_range;
    let (ymin, ymax) = y_range;
    let x0 = MULTI_LEFT;
    let y0 = MULTI_TOP;
    let plot_width = plot_right - MULTI_LEFT;
    let plot_height = plot_bottom - MULTI_TOP;
    let interval_count = f64::from(config.tick_count - 1);
    if plot_height / interval_count < 12.0 {
        return Err(Error::input(
            "Too many vertical ticks for this figure height; reduce tick count or increase height",
        ));
    }
    for i in 0..config.tick_count {
        let t = f64::from(i) / interval_count;
        let x_value = match config.x_scale {
            AxisScale::Linear => xmin + (xmax - xmin) * t,
            AxisScale::Log10 => 10f64.powf(xmin + (xmax - xmin) * t),
        };
        let y_value = match config.y_scale {
            AxisScale::Linear => ymin + (ymax - ymin) * t,
            AxisScale::Log10 => 10f64.powf(ymin + (ymax - ymin) * t),
        };
        let x_label = escape_xml(&format_tick(x_value, config.tick_format));
        let y_label = escape_xml(&format_tick(y_value, config.tick_format));
        if x_label.chars().count() as f64 * 6.0 + 4.0 > plot_width / interval_count
            || y_label.chars().count() as f64 * 6.0 > x0 - 12.0
        {
            return Err(Error::input(
                "Axis tick labels do not fit; reduce precision or tick count, or increase figure size",
            ));
        }
        let anchor = if i == 0 {
            "start"
        } else if i + 1 == config.tick_count {
            "end"
        } else {
            "middle"
        };
        let x = x0 + t * plot_width;
        let y = plot_bottom - t * plot_height;
        let _ = write!(
            svg,
            r##"<path d="M {x:.3} {y0} V {plot_bottom}" stroke="#dddddd"/><path d="M {x0} {y:.3} H {plot_right}" stroke="#dddddd"/><text x="{x:.3}" y="{}" text-anchor="{anchor}" fill="black" font-size="10">{x_label}</text><text x="{}" y="{:.3}" text-anchor="end" fill="black" font-size="10">{y_label}</text>"##,
            plot_bottom + 16.0,
            x0 - 8.0,
            y + 3.0
        );
    }
    Ok(())
}

fn write_marker(svg: &mut String, marker: Marker, x: f64, y: f64, size: f64, color: &str) {
    match marker {
        Marker::Circle => {
            let _ = write!(
                svg,
                r#"<circle cx="{x:.3}" cy="{y:.3}" r="{size:.3}" fill="{color}"/>"#
            );
        }
        Marker::Square => {
            let _ = write!(
                svg,
                r#"<rect x="{:.3}" y="{:.3}" width="{:.3}" height="{:.3}" fill="{color}"/>"#,
                x - size,
                y - size,
                size * 2.0,
                size * 2.0
            );
        }
        Marker::Triangle => {
            let _ = write!(
                svg,
                r#"<path d="M {x:.3} {:.3} L {:.3} {:.3} L {:.3} {:.3} Z" fill="{color}"/>"#,
                y - size - 1.0,
                x + size + 1.0,
                y + size,
                x - size - 1.0,
                y + size
            );
        }
        Marker::Diamond => {
            let _ = write!(
                svg,
                r#"<path d="M {x:.3} {:.3} L {:.3} {y:.3} L {x:.3} {:.3} L {:.3} {y:.3} Z" fill="{color}"/>"#,
                y - size - 1.0,
                x + size + 1.0,
                y + size + 1.0,
                x - size - 1.0
            );
        }
        Marker::Cross => {
            let _ = write!(
                svg,
                r#"<path d="M {:.3} {y:.3} H {:.3} M {x:.3} {:.3} V {:.3}" stroke="{color}" stroke-width="2"/>"#,
                x - size,
                x + size,
                y - size,
                y + size
            );
        }
    }
}

fn plot_svg(
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    kind: PlotKind,
    style: SeriesStyle,
    labels: Option<FigureLabels<'_>>,
) -> Result<String> {
    if points.is_empty()
        || points.len() > 10000
        || !(200..=4000).contains(&width)
        || !(200..=4000).contains(&height)
        || points.iter().any(|(x, y)| !x.is_finite() || !y.is_finite())
    {
        return Err(Error::input("Invalid points or figure dimensions"));
    }
    let (mut xmin, mut xmax, mut ymin, mut ymax) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for &(x, y) in points {
        xmin = xmin.min(x);
        xmax = xmax.max(x);
        ymin = ymin.min(y);
        ymax = ymax.max(y);
    }
    if xmin == xmax
        || (ymin == ymax && matches!(kind, PlotKind::Scatter))
        || !(xmax - xmin).is_finite()
        || !(ymax - ymin).is_finite()
    {
        return Err(Error::input("Axes need nonconstant finite ranges"));
    }
    let (w, h) = (width as f64, height as f64);
    let default_title = match kind {
        PlotKind::Scatter => "Scatter plot",
        PlotKind::Line => "Line chart",
    };
    let title = labels.map_or(default_title, |labels| labels.title);
    let title = escape_xml(title);
    let (left, top, right, bottom) = if labels.is_some() {
        (72.0, 40.0, 24.0, 66.0)
    } else {
        (60.0, 20.0, 20.0, 50.0)
    };
    let plot_bottom = h - bottom;
    let plot_width = w - left - right;
    let plot_height = plot_bottom - top;
    let mut s = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img"><title>{title}</title><rect width="100%" height="100%" fill="white"/><g stroke="black" fill="none"><path d="M {left} {top} V {plot_bottom} H {}"/>"#,
        w - right
    );
    if labels.is_some() {
        let _ = write!(
            s,
            r#"<text x="{}" y="22" text-anchor="middle" fill="black" font-size="14" font-family="sans-serif">{title}</text>"#,
            (left + w - right) / 2.0
        );
    }
    let coordinates = points.iter().map(|&(x, y)| {
        let px = left + (x - xmin) / (xmax - xmin) * plot_width;
        let y_fraction = if ymin == ymax {
            0.5
        } else {
            (y - ymin) / (ymax - ymin)
        };
        let py = plot_bottom - y_fraction * plot_height;
        (px, py)
    });
    match kind {
        PlotKind::Scatter => {
            for (px, py) in coordinates {
                match style.marker {
                    Marker::Circle => {
                        let _ = write!(
                            s,
                            r#"<circle cx="{px:.3}" cy="{py:.3}" r="3" fill="{}"/>"#,
                            style.color
                        );
                    }
                    Marker::Square => {
                        let _ = write!(
                            s,
                            r#"<rect x="{:.3}" y="{:.3}" width="6" height="6" fill="{}"/>"#,
                            px - 3.0,
                            py - 3.0,
                            style.color
                        );
                    }
                    Marker::Triangle => {
                        let _ = write!(
                            s,
                            r#"<path d="M {px:.3} {:.3} L {:.3} {:.3} L {:.3} {:.3} Z" fill="{}"/>"#,
                            py - 4.0,
                            px + 4.0,
                            py + 3.0,
                            px - 4.0,
                            py + 3.0,
                            style.color
                        );
                    }
                    Marker::Diamond => {
                        let _ = write!(
                            s,
                            r#"<path d="M {px:.3} {:.3} L {:.3} {py:.3} L {px:.3} {:.3} L {:.3} {py:.3} Z" fill="{}"/>"#,
                            py - 4.0,
                            px + 4.0,
                            py + 4.0,
                            px - 4.0,
                            style.color
                        );
                    }
                    Marker::Cross => {
                        let _ = write!(
                            s,
                            r#"<path d="M {:.3} {py:.3} H {:.3} M {px:.3} {:.3} V {:.3}" stroke="{}"/>"#,
                            px - 3.0,
                            px + 3.0,
                            py - 3.0,
                            py + 3.0,
                            style.color
                        );
                    }
                }
            }
        }
        PlotKind::Line => {
            let dash = if style.dashed {
                " stroke-dasharray=\"7 4\""
            } else {
                ""
            };
            let _ = write!(
                s,
                r#"<polyline stroke="{}" stroke-width="2"{} points=""#,
                style.color, dash
            );
            for (px, py) in coordinates {
                let _ = write!(s, " {px:.3},{py:.3}");
            }
            s.push_str(r#""/>"#);
        }
    }
    let _ = write!(
        s,
        r#"</g><g fill="black" font-size="12" font-family="sans-serif"><text x="{left}" y="{}">{xmin:.4}</text><text x="{}" y="{}" text-anchor="end">{xmax:.4}</text>"#,
        if labels.is_some() { h - 44.0 } else { h - 32.0 },
        w - right,
        if labels.is_some() { h - 44.0 } else { h - 32.0 }
    );
    if ymin == ymax {
        let _ = write!(
            s,
            r#"<text x="{}" y="{}" text-anchor="end">{ymin:.4}</text>"#,
            left - 8.0,
            (top + plot_bottom) / 2.0
        );
    } else {
        let _ = write!(
            s,
            r#"<text x="{}" y="{}" text-anchor="end">{ymax:.4}</text><text x="{}" y="{}" text-anchor="end">{ymin:.4}</text>"#,
            left - 8.0,
            top + 4.0,
            left - 8.0,
            plot_bottom
        );
    }
    if let Some(labels) = labels {
        let x_axis = escape_xml(labels.x_axis);
        let y_axis = escape_xml(labels.y_axis);
        let _ = write!(
            s,
            r#"<text x="{}" y="{}" text-anchor="middle" fill="black" font-size="12" font-family="sans-serif">{x_axis}</text><text x="16" y="{}" transform="rotate(-90 16 {})" text-anchor="middle" fill="black" font-size="12" font-family="sans-serif">{y_axis}</text>"#,
            (left + w - right) / 2.0,
            h - 10.0,
            (top + plot_bottom) / 2.0,
            (top + plot_bottom) / 2.0
        );
    }
    s.push_str("</g></svg>");
    Ok(s)
}

fn escape_xml(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(character),
        }
    }
    escaped
}
pub fn export_scatter(path: &Path, points: &[(f64, f64)], width: u32, height: u32) -> Result<()> {
    write_bytes(path, scatter_svg(points, width, height)?.as_bytes())
}
/// Export a styled scatter plot to a new path without overwriting an existing file.
pub fn export_scatter_svg_styled(
    path: &Path,
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    style: SeriesStyle,
) -> Result<()> {
    write_bytes(
        path,
        scatter_svg_styled(points, width, height, style)?.as_bytes(),
    )
}
/// Write a vector line chart to a new path, preserving any existing file.
pub fn export_line(path: &Path, points: &[(f64, f64)], width: u32, height: u32) -> Result<()> {
    write_bytes(path, line_svg(points, width, height)?.as_bytes())
}
/// Export a styled line chart to a new path without overwriting an existing file.
pub fn export_line_svg_styled(
    path: &Path,
    points: &[(f64, f64)],
    width: u32,
    height: u32,
    style: SeriesStyle,
) -> Result<()> {
    write_bytes(
        path,
        line_svg_styled(points, width, height, style)?.as_bytes(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palettes::palette;

    #[test]
    fn scalar_scatter_renders_a_labeled_quantitative_colorbar() {
        let viridis = palette("viridis").unwrap();
        let points = [
            ColorMappedPoint {
                x: 0.0,
                y: 0.0,
                value: 0.0,
            },
            ColorMappedPoint {
                x: 1.0,
                y: 2.0,
                value: 5.0,
            },
            ColorMappedPoint {
                x: 2.0,
                y: 1.0,
                value: 10.0,
            },
        ];
        let svg = color_mapped_scatter_svg(
            &points,
            900,
            600,
            FigureLabels {
                title: "Response map",
                x_axis: "Distance (m)",
                y_axis: "Time (s)",
            },
            ColorMappedScatterConfig::default(),
            ColorbarConfig {
                palette: viridis,
                label: "Temperature & salinity",
                minimum: None,
                maximum: None,
                center: None,
                tick_count: 3,
                tick_format: TickFormat::Fixed { decimals: 1 },
            },
        )
        .unwrap();

        assert!(svg.contains("<title>Response map</title>"));
        assert!(svg.contains("point color encodes Temperature &amp; salinity"));
        assert!(
            svg.contains("aria-label=\"Temperature &amp; salinity colorbar for viridis palette\"")
        );
        assert!(svg.contains("fill=\"#440154\""));
        assert!(svg.contains("fill=\"#FDE725\""));
        assert!(svg.contains("stroke=\"#222222\""));
        assert_eq!(svg.matches("<circle ").count(), points.len());
        assert_eq!(svg.matches("<rect x=\"").count(), 65);
        assert!(svg.contains("0.0"));
        assert!(svg.contains("10.0"));
        assert!(!svg.contains("<image"));

        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("scalar.svg");
        export_color_mapped_scatter_svg(
            &output,
            &points,
            900,
            600,
            FigureLabels {
                title: "Response map",
                x_axis: "Distance (m)",
                y_axis: "Time (s)",
            },
            ColorMappedScatterConfig::default(),
            ColorbarConfig {
                palette: viridis,
                label: "Temperature & salinity",
                minimum: None,
                maximum: None,
                center: None,
                tick_count: 3,
                tick_format: TickFormat::Fixed { decimals: 1 },
            },
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(&output).unwrap(), svg);
        assert!(export_color_mapped_scatter_svg(
            &output,
            &points,
            900,
            600,
            FigureLabels {
                title: "Response map",
                x_axis: "Distance (m)",
                y_axis: "Time (s)",
            },
            ColorMappedScatterConfig::default(),
            ColorbarConfig {
                palette: viridis,
                label: "Temperature & salinity",
                minimum: None,
                maximum: None,
                center: None,
                tick_count: 3,
                tick_format: TickFormat::Fixed { decimals: 1 },
            },
        )
        .is_err());
    }

    #[test]
    fn scalar_scatter_validates_palette_limits_values_and_bounds() {
        let viridis = palette("viridis").unwrap();
        let qualitative = palette("batlowS").unwrap();
        let points = [
            ColorMappedPoint {
                x: 0.0,
                y: 1.0,
                value: 2.0,
            },
            ColorMappedPoint {
                x: 1.0,
                y: 2.0,
                value: 8.0,
            },
        ];
        let labels = FigureLabels {
            title: "Map",
            x_axis: "X",
            y_axis: "Y",
        };
        let config = ColorMappedScatterConfig::default();
        let colorbar = ColorbarConfig {
            palette: viridis,
            label: "Value",
            minimum: Some(3.0),
            maximum: Some(7.0),
            center: None,
            tick_count: 3,
            tick_format: TickFormat::Scientific {
                significant_digits: 2,
            },
        };
        assert!(color_mapped_scatter_svg(&points, 900, 600, labels, config, colorbar).is_ok());
        assert!(color_mapped_scatter_svg(
            &points,
            900,
            600,
            labels,
            config,
            ColorbarConfig {
                palette: qualitative,
                ..colorbar
            }
        )
        .is_err());
        assert!(color_mapped_scatter_svg(
            &points,
            900,
            600,
            labels,
            config,
            ColorbarConfig {
                maximum: None,
                ..colorbar
            }
        )
        .is_err());
        assert!(color_mapped_scatter_svg(
            &points,
            900,
            600,
            labels,
            config,
            ColorbarConfig {
                minimum: Some(7.0),
                maximum: Some(3.0),
                ..colorbar
            }
        )
        .is_err());
        let nonfinite = [
            points[0],
            ColorMappedPoint {
                value: f64::NAN,
                ..points[1]
            },
        ];
        assert!(color_mapped_scatter_svg(&nonfinite, 900, 600, labels, config, colorbar).is_err());
        let too_many = vec![points[0]; MAX_SERIES_POINTS + 1];
        assert!(color_mapped_scatter_svg(&too_many, 900, 600, labels, config, colorbar).is_err());
    }

    #[test]
    fn diverging_scalar_palette_requires_and_uses_its_meaningful_center() {
        let vik = palette("vik").unwrap();
        let points = [
            ColorMappedPoint {
                x: 0.0,
                y: 0.0,
                value: -2.0,
            },
            ColorMappedPoint {
                x: 1.0,
                y: 2.0,
                value: 0.0,
            },
            ColorMappedPoint {
                x: 2.0,
                y: 1.0,
                value: 1.0,
            },
        ];
        let labels = FigureLabels {
            title: "Difference",
            x_axis: "X",
            y_axis: "Y",
        };
        let axes = ColorMappedScatterConfig::default();
        let colorbar = ColorbarConfig {
            palette: vik,
            label: "Difference from baseline",
            minimum: Some(-2.0),
            maximum: Some(2.0),
            center: Some(0.0),
            tick_count: 3,
            tick_format: TickFormat::Fixed { decimals: 0 },
        };
        let svg = color_mapped_scatter_svg(&points, 900, 600, labels, axes, colorbar).unwrap();
        assert!(svg.contains("diverging midpoint at 0"));
        let [red, green, blue] = vik.sample_continuous_rgb(0.5).unwrap();
        assert!(svg.contains(&format!("fill=\"#{red:02X}{green:02X}{blue:02X}\"")));
        assert!(color_mapped_scatter_svg(
            &points,
            900,
            600,
            labels,
            axes,
            ColorbarConfig {
                center: None,
                ..colorbar
            }
        )
        .is_err());
        assert!(color_mapped_scatter_svg(
            &points,
            900,
            600,
            labels,
            axes,
            ColorbarConfig {
                center: Some(-2.0),
                ..colorbar
            }
        )
        .is_err());
        assert!(color_mapped_scatter_svg(
            &points,
            900,
            600,
            labels,
            axes,
            ColorbarConfig {
                palette: palette("viridis").unwrap(),
                ..colorbar
            }
        )
        .is_err());
    }

    #[test]
    fn monochrome_styles_are_distinct_and_bounded_for_plot_kind() {
        let lines = (0..10)
            .map(SeriesStyle::monochrome_line)
            .collect::<Result<Vec<_>>>()
            .unwrap();
        assert!(lines.iter().all(|style| style.color == "#000000"));
        for left in 0..lines.len() {
            for right in left + 1..lines.len() {
                assert_ne!(lines[left], lines[right]);
            }
        }
        assert!(SeriesStyle::monochrome_line(10).is_err());

        let scatter = (0..5)
            .map(SeriesStyle::monochrome_scatter)
            .collect::<Result<Vec<_>>>()
            .unwrap();
        assert!(scatter.iter().all(|style| style.color == "#000000"));
        assert!(scatter.iter().all(|style| !style.dashed));
        assert!(SeriesStyle::monochrome_scatter(5).is_err());

        let labels = [
            "Series 1",
            "Series 2",
            "Series 3",
            "Series 4",
            "Series 5",
            "Series 6",
            "Series 7",
            "Series 8",
            "Series 9",
            "Series 10",
        ];
        let points = [(0.0, 0.0), (1.0, 1.0)];
        let series = labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                Ok(FigureSeries::new(
                    label,
                    &points,
                    SeriesStyle::monochrome_line(index)?,
                ))
            })
            .collect::<Result<Vec<_>>>()
            .unwrap();
        let chart = line_series_svg_labeled(
            &series,
            1000,
            900,
            FigureLabels {
                title: "Print test",
                x_axis: "X",
                y_axis: "Y",
            },
        )
        .unwrap();
        assert_eq!(chart.matches("<polyline ").count(), 10);
        assert_eq!(chart.matches("stroke-dasharray=\"7 4\"").count(), 10);
        assert!(chart.contains("stroke=\"#000000\""));
        assert!(chart.contains("<rect "));
        assert!(chart.contains("aria-label=\"Legend\""));
    }

    #[test]
    fn line_chart_preserves_order_and_exports_once() {
        let points = [(3.0, 0.0), (1.0, 5.0), (2.0, 2.5)];
        let chart = line_svg(&points, 640, 480).unwrap();
        assert!(chart.contains("<title>Line chart</title>"));
        assert!(chart.contains(r#"points=" 620.000,430.000 60.000,20.000 340.000,225.000""#));
        assert!(!chart.contains("<image"));
        assert!(line_svg(&points[..1], 640, 480).is_err());
        let flat = line_svg(&[(1.0, 2.5), (3.0, 2.5)], 640, 480).unwrap();
        assert!(flat.contains(r#"points=" 60.000,225.000 620.000,225.000""#));
        assert_eq!(flat.matches(">2.5000</text>").count(), 1);
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("line.svg");
        export_line(&output, &points, 640, 480).unwrap();
        assert!(export_line(&output, &points, 640, 480).is_err());
        assert_eq!(std::fs::read_to_string(output).unwrap(), chart);
    }

    #[test]
    fn vector() {
        let s = scatter_svg(&[(0., 0.), (1., 2.)], 640, 480).unwrap();
        assert_eq!(s.matches("<circle").count(), 2);
        assert!(!s.contains("<image"));
        assert!(scatter_svg(&[(1., 2.)], 640, 480).is_err());
    }

    #[test]
    fn accessible_series_style_uses_marker_and_dash_channels() {
        let style = SeriesStyle {
            color: "#336699",
            marker: Marker::Diamond,
            dashed: true,
        };
        let scatter = scatter_svg_styled(&[(0., 0.), (1., 2.)], 640, 480, style).unwrap();
        assert!(scatter.contains("<path d=\"M "));
        assert!(scatter.contains("fill=\"#336699\""));
        let line = line_svg_styled(&[(0., 0.), (1., 2.)], 640, 480, style).unwrap();
        assert!(line.contains("stroke-dasharray=\"7 4\""));
        assert!(!line.contains("textLength="));
        assert!(line.contains("stroke=\"#336699\""));
        assert!(scatter_svg_styled(
            &[(0., 0.), (1., 2.)],
            640,
            480,
            SeriesStyle {
                color: "red\" onload=\"x",
                ..style
            }
        )
        .is_err());
    }

    #[test]
    fn labeled_figure_escapes_metadata_and_reserves_axis_margins() {
        let labels = FigureLabels {
            title: "Dose < response",
            x_axis: "Dose & time (mg·h)",
            y_axis: "Δ response %",
        };
        let figure = scatter_svg_labeled(
            &[(0.0, 1.0), (1.0, 3.0)],
            640,
            480,
            SeriesStyle::MONOCHROME,
            labels,
        )
        .unwrap();

        assert!(figure.contains("<title>Dose &lt; response</title>"));
        assert!(figure.contains(">Dose &lt; response</text>"));
        assert!(figure.contains("Dose &amp; time (mg·h)</text>"));
        assert!(figure.contains("rotate(-90 16 227)"));
        assert!(figure.contains("M 72 40 V 414 H 616"));
        assert!(!figure.contains("<image"));

        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("dose-response.svg");
        export_scatter_svg_labeled(
            &output,
            &[(0.0, 1.0), (1.0, 3.0)],
            640,
            480,
            SeriesStyle::MONOCHROME,
            labels,
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(&output).unwrap(), figure);
        assert!(export_scatter_svg_labeled(
            &output,
            &[(0.0, 1.0), (1.0, 3.0)],
            640,
            480,
            SeriesStyle::MONOCHROME,
            labels,
        )
        .is_err());
    }

    #[test]
    fn labeled_line_chart_rejects_control_and_unbounded_labels() {
        let points = [(0.0, 1.0), (1.0, 2.0)];
        let style = SeriesStyle::MONOCHROME;
        assert!(line_svg_labeled(
            &points,
            640,
            480,
            style,
            FigureLabels {
                title: "bad\nlabel",
                x_axis: "x",
                y_axis: "y",
            }
        )
        .is_err());
        let long_label = "x".repeat(257);
        assert!(line_svg_labeled(
            &points,
            640,
            480,
            style,
            FigureLabels {
                title: &long_label,
                x_axis: "x",
                y_axis: "y",
            }
        )
        .is_err());
    }

    static FIRST_POINTS: [(f64, f64); 3] = [(0.0, 1.0), (1.0, 3.0), (2.0, 2.0)];
    static SECOND_POINTS: [(f64, f64); 3] = [(0.0, 2.0), (1.0, 1.0), (2.0, 4.0)];

    fn fixture_series() -> [FigureSeries<'static>; 2] {
        let categorical = palette("batlowS").unwrap();
        [
            FigureSeries::new(
                "Control",
                &FIRST_POINTS,
                categorical.series_style(0, Marker::Circle, false).unwrap(),
            ),
            FigureSeries::new(
                "Treatment <A>",
                &SECOND_POINTS,
                categorical.series_style(1, Marker::Triangle, true).unwrap(),
            ),
        ]
    }

    fn fixture_labels() -> FigureLabels<'static> {
        FigureLabels {
            title: "Response comparison",
            x_axis: "Dose (mg)",
            y_axis: "Response <units>",
        }
    }

    #[test]
    fn multi_series_line_and_scatter_share_axes_and_render_accessible_legends() {
        let series = fixture_series();
        let line = line_series_svg_labeled(&series, 800, 600, fixture_labels()).unwrap();
        assert!(line.contains("role=\"group\" aria-label=\"Legend\""));
        assert!(line.contains("Control</text>"));
        assert!(line.contains("Treatment &lt;A&gt;</text>"));
        assert!(line.contains(
            "<desc>Response comparison; X axis: Dose (mg); Y axis: Response &lt;units&gt;; Series: Control, Treatment &lt;A&gt;</desc>"
        ));
        assert!(line.contains("stroke-dasharray=\"7 4\""));
        assert!(line.contains("<circle"));
        assert!(line.matches("<polyline").count() == 2);
        assert!(line.contains("Response &lt;units&gt;</text>"));

        let scatter = scatter_series_svg_labeled(&series, 800, 600, fixture_labels()).unwrap();
        assert!(scatter.contains("<circle"));
        assert!(scatter.contains("Z\" fill=\"#"));
        assert!(scatter.contains("Treatment &lt;A&gt;</text>"));
        assert!(!scatter.contains("<polyline"));
    }

    #[test]
    fn configured_log_axes_emit_deterministic_ticks_and_preserve_units() {
        let series = [FigureSeries::new(
            "growth",
            &[(1.0, 1.0), (100.0, 10_000.0)],
            SeriesStyle::MONOCHROME,
        )];
        let chart = line_series_svg_configured(
            &series,
            900,
            520,
            FigureLabels {
                title: "Growth curve",
                x_axis: "Time (s)",
                y_axis: "Count (items)",
            },
            FigureConfig {
                x_scale: AxisScale::Log10,
                y_scale: AxisScale::Log10,
                tick_count: 3,
                tick_format: TickFormat::Scientific {
                    significant_digits: 2,
                },
                show_legend: true,
            },
        )
        .unwrap();
        assert!(chart.contains("1.0e0"));
        assert!(chart.contains("1.0e2"));
        assert!(chart.contains("Time (s)"));
        assert!(chart.contains("Count (items)"));
        assert!(chart.contains("aria-label=\"Legend\""));
        assert!(chart.contains("stroke=\"#dddddd\""));
    }

    #[test]
    fn configured_axes_reject_nonpositive_log_values_and_invalid_controls() {
        let series = [FigureSeries::new(
            "data",
            &[(0.0, 1.0), (2.0, 3.0)],
            SeriesStyle::MONOCHROME,
        )];
        let labels = FigureLabels {
            title: "Data",
            x_axis: "x",
            y_axis: "y",
        };
        let log_x = FigureConfig {
            x_scale: AxisScale::Log10,
            ..FigureConfig::default()
        };
        assert!(line_series_svg_configured(&series, 800, 500, labels, log_x).is_err());

        let positive = [FigureSeries::new(
            "data",
            &[(1.0, 1.0), (2.0, 3.0)],
            SeriesStyle::MONOCHROME,
        )];
        assert!(line_series_svg_configured(
            &positive,
            800,
            500,
            labels,
            FigureConfig {
                tick_count: 1,
                ..FigureConfig::default()
            }
        )
        .is_err());
        assert!(line_series_svg_configured(
            &positive,
            800,
            500,
            labels,
            FigureConfig {
                tick_format: TickFormat::Fixed { decimals: 9 },
                ..FigureConfig::default()
            }
        )
        .is_err());
    }

    #[test]
    fn configured_figure_can_hide_legend_without_losing_accessible_series_description() {
        let series = [FigureSeries::new(
            "reference series",
            &[(0.0, 1.0), (1.0, 2.0)],
            SeriesStyle::MONOCHROME,
        )];
        let chart = scatter_series_svg_configured(
            &series,
            600,
            400,
            FigureLabels {
                title: "Unlabelled legend",
                x_axis: "x (m)",
                y_axis: "y (m)",
            },
            FigureConfig {
                show_legend: false,
                ..FigureConfig::default()
            },
        )
        .unwrap();
        assert!(!chart.contains("aria-label=\"Legend\""));
        assert!(chart.contains("Series: reference series"));
        assert!(chart.contains("x (m)"));
        assert!(chart.contains("y (m)"));
    }

    #[test]
    fn error_bar_figures_include_estimates_bounds_and_accessible_series_labels() {
        let points_a = [
            ErrorBarPoint {
                x: 0.0,
                estimate: 1.0,
                lower: 0.5,
                upper: 1.8,
            },
            ErrorBarPoint {
                x: 1.0,
                estimate: 2.0,
                lower: 1.4,
                upper: 2.6,
            },
        ];
        let points_b = [
            ErrorBarPoint {
                x: 0.0,
                estimate: 1.4,
                lower: 1.0,
                upper: 1.9,
            },
            ErrorBarPoint {
                x: 1.0,
                estimate: 2.4,
                lower: 1.8,
                upper: 3.2,
            },
        ];
        let palette = palette("batlowS").unwrap();
        let series = [
            ErrorBarSeries::new(
                "Control",
                &points_a,
                palette.series_style(0, Marker::Circle, false).unwrap(),
            ),
            ErrorBarSeries::new(
                "Treatment <A>",
                &points_b,
                palette.series_style(1, Marker::Triangle, true).unwrap(),
            ),
        ];
        let svg = error_bar_series_svg_labeled(&series, 800, 600, fixture_labels()).unwrap();
        assert!(svg.contains("vertical bars show supplied lower and upper bounds"));
        assert!(svg.contains("Treatment &lt;A&gt;</text>"));
        assert!(svg.contains("role=\"group\" aria-label=\"Legend\""));
        assert_eq!(svg.matches("<g stroke=\"#").count(), 4);
        assert!(svg.contains("<circle"));
        assert!(svg.contains("<path d=\"M 72"));

        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("uncertainty.svg");
        export_error_bar_series_svg_labeled(&output, &series, 800, 600, fixture_labels()).unwrap();
        assert_eq!(std::fs::read_to_string(&output).unwrap(), svg);
        assert!(
            export_error_bar_series_svg_labeled(&output, &series, 800, 600, fixture_labels())
                .is_err()
        );
    }

    #[test]
    fn error_bar_figures_reject_invalid_intervals_ranges_labels_and_point_budgets() {
        let style = SeriesStyle::MONOCHROME;
        let labels = fixture_labels();
        let valid = [
            ErrorBarPoint {
                x: 0.0,
                estimate: 1.0,
                lower: 0.5,
                upper: 1.5,
            },
            ErrorBarPoint {
                x: 1.0,
                estimate: 2.0,
                lower: 1.5,
                upper: 2.5,
            },
        ];
        assert!(error_bar_series_svg_labeled(&[], 800, 600, labels).is_err());
        assert!(error_bar_series_svg_labeled(
            &[ErrorBarSeries::new("x", &valid, style)],
            320,
            600,
            labels
        )
        .is_err());
        let invalid = [ErrorBarPoint {
            x: 0.0,
            estimate: 2.0,
            lower: 1.0,
            upper: 1.5,
        }];
        let varying = [ErrorBarPoint {
            x: 1.0,
            estimate: 2.0,
            lower: 1.0,
            upper: 3.0,
        }];
        assert!(error_bar_series_svg_labeled(
            &[ErrorBarSeries::new("bad", &invalid, style)],
            800,
            600,
            labels
        )
        .is_err());
        assert!(error_bar_series_svg_labeled(
            &[ErrorBarSeries::new("constant x", &varying, style)],
            800,
            600,
            labels
        )
        .is_err());
        let bad_label = [ErrorBarSeries::new("line\nbreak", &valid, style)];
        assert!(error_bar_series_svg_labeled(&bad_label, 800, 600, labels).is_err());
        let duplicate = [ErrorBarSeries::new("same", &valid, style); 2];
        assert!(error_bar_series_svg_labeled(&duplicate, 800, 600, labels).is_err());
        let mut oversized = vec![valid[0]; MAX_SERIES_POINTS + 1];
        for (index, point) in oversized.iter_mut().enumerate() {
            point.x = index as f64;
        }
        let oversized_series = [ErrorBarSeries::new("large", &oversized, style)];
        assert!(error_bar_series_svg_labeled(&oversized_series, 800, 600, labels).is_err());
    }

    #[test]
    fn configured_error_bars_share_log_axes_ticks_and_units() {
        let points = [
            ErrorBarPoint {
                x: 0.25,
                estimate: 1.5,
                lower: 1.0,
                upper: 2.0,
            },
            ErrorBarPoint {
                x: 4.0,
                estimate: 3.0,
                lower: 2.5,
                upper: 3.5,
            },
        ];
        let series = [ErrorBarSeries::new(
            "Treatment",
            &points,
            SeriesStyle::MONOCHROME,
        )];
        let svg = error_bar_series_svg_configured(
            &series,
            900,
            520,
            FigureLabels {
                title: "Dose response",
                x_axis: "Dose (mg)",
                y_axis: "Response (a.u.)",
            },
            FigureConfig {
                x_scale: AxisScale::Log10,
                tick_count: 3,
                tick_format: TickFormat::Scientific {
                    significant_digits: 3,
                },
                show_legend: false,
                ..FigureConfig::default()
            },
        )
        .unwrap();
        assert!(svg.contains("2.50e-1"));
        assert!(svg.contains("1.00e0"));
        assert!(svg.contains("4.00e0"));
        assert!(svg.contains("Dose (mg)"));
        assert!(svg.contains("Response (a.u.)"));
        assert!(svg.contains("vertical bars show supplied lower and upper bounds"));
        assert!(!svg.contains("aria-label=\"Legend\""));
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("configured-uncertainty.svg");
        let config = FigureConfig {
            x_scale: AxisScale::Log10,
            tick_count: 3,
            tick_format: TickFormat::Scientific {
                significant_digits: 3,
            },
            show_legend: false,
            ..FigureConfig::default()
        };
        export_error_bar_series_svg_configured(
            &output,
            &series,
            900,
            520,
            FigureLabels {
                title: "Dose response",
                x_axis: "Dose (mg)",
                y_axis: "Response (a.u.)",
            },
            config,
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(&output).unwrap(), svg);
        assert!(export_error_bar_series_svg_configured(
            &output,
            &series,
            900,
            520,
            FigureLabels {
                title: "Dose response",
                x_axis: "Dose (mg)",
                y_axis: "Response (a.u.)",
            },
            config,
        )
        .is_err());
    }

    #[test]
    fn configured_error_bars_reject_invalid_bounds_and_log_domain_values() {
        let labels = fixture_labels();
        let valid = [
            ErrorBarPoint {
                x: 0.5,
                estimate: 1.5,
                lower: 1.0,
                upper: 2.0,
            },
            ErrorBarPoint {
                x: 2.0,
                estimate: 3.0,
                lower: 2.5,
                upper: 3.5,
            },
        ];
        let series = [ErrorBarSeries::new(
            "Valid",
            &valid,
            SeriesStyle::MONOCHROME,
        )];
        let log_y = FigureConfig {
            y_scale: AxisScale::Log10,
            ..FigureConfig::default()
        };
        assert!(error_bar_series_svg_configured(&series, 800, 600, labels, log_y).is_ok());

        let nonpositive_lower = [
            ErrorBarPoint {
                x: 0.5,
                estimate: 1.5,
                lower: 0.0,
                upper: 2.0,
            },
            valid[1],
        ];
        let bad_lower = [ErrorBarSeries::new(
            "Invalid lower bound",
            &nonpositive_lower,
            SeriesStyle::MONOCHROME,
        )];
        assert!(error_bar_series_svg_configured(&bad_lower, 800, 600, labels, log_y).is_err());

        let nonfinite = [
            ErrorBarPoint {
                x: 0.5,
                estimate: f64::INFINITY,
                lower: 1.0,
                upper: 2.0,
            },
            valid[1],
        ];
        let bad_estimate = [ErrorBarSeries::new(
            "Nonfinite estimate",
            &nonfinite,
            SeriesStyle::MONOCHROME,
        )];
        assert!(error_bar_series_svg_configured(
            &bad_estimate,
            800,
            600,
            labels,
            FigureConfig::default()
        )
        .is_err());

        let nonfinite_bound = [
            ErrorBarPoint {
                x: 0.5,
                estimate: 1.5,
                lower: f64::NAN,
                upper: 2.0,
            },
            valid[1],
        ];
        let bad_bound = [ErrorBarSeries::new(
            "Nonfinite bound",
            &nonfinite_bound,
            SeriesStyle::MONOCHROME,
        )];
        assert!(error_bar_series_svg_configured(
            &bad_bound,
            800,
            600,
            labels,
            FigureConfig::default()
        )
        .is_err());
    }

    #[test]
    fn multi_series_export_preserves_existing_files_and_rejects_unfittable_layouts() {
        let series = fixture_series();
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("series.svg");
        export_line_series_svg_labeled(&output, &series, 800, 600, fixture_labels()).unwrap();
        let original = std::fs::read_to_string(&output).unwrap();
        assert_eq!(
            original,
            include_str!("../test-fixtures/multiseries-line.svg")
        );
        assert!(
            export_scatter_series_svg_labeled(&output, &series, 800, 600, fixture_labels())
                .is_err()
        );
        assert_eq!(std::fs::read_to_string(&output).unwrap(), original);
        assert!(line_series_svg_labeled(&[], 800, 600, fixture_labels()).is_err());
        assert!(line_series_svg_labeled(&series, 320, 600, fixture_labels()).is_err());
        let crowded_legend = [series[0]; 6];
        assert!(line_series_svg_labeled(&crowded_legend, 800, 200, fixture_labels()).is_err());
        let bad_label = [FigureSeries::new(
            "invalid\nlegend",
            series[0].points,
            series[0].style,
        )];
        assert!(line_series_svg_labeled(&bad_label, 800, 600, fixture_labels()).is_err());
        let duplicate_label = [series[0], series[0]];
        assert!(line_series_svg_labeled(&duplicate_label, 800, 600, fixture_labels()).is_err());
    }

    #[cfg(feature = "figure-pdf")]
    #[test]
    fn pdf_export_is_vector_sized_and_does_not_overwrite() {
        let series = fixture_series();
        let dimensions = FigureDimensions::new(210.0, 148.0);
        let pdf = line_series_pdf(&series, dimensions, fixture_labels()).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let content = String::from_utf8_lossy(&pdf);
        assert!(content.contains("/MediaBox"));
        assert!(!content.contains("/Subtype /Image"));

        let positive_points = [(1.0, 1.0), (10.0, 100.0)];
        let positive_series = [FigureSeries::new(
            "Logarithmic",
            &positive_points,
            SeriesStyle::MONOCHROME,
        )];
        let configured = line_series_pdf_configured(
            &positive_series,
            dimensions,
            fixture_labels(),
            FigureConfig {
                x_scale: AxisScale::Log10,
                y_scale: AxisScale::Log10,
                tick_count: 3,
                tick_format: TickFormat::Scientific {
                    significant_digits: 3,
                },
                show_legend: false,
            },
        )
        .unwrap();
        assert!(configured.starts_with(b"%PDF-"));

        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("figure.pdf");
        export_line_series_pdf(&output, &series, dimensions, fixture_labels()).unwrap();
        assert_eq!(std::fs::read(&output).unwrap(), pdf);
        assert!(export_scatter_series_pdf(&output, &series, dimensions, fixture_labels()).is_err());
        assert_eq!(std::fs::read(&output).unwrap(), pdf);
    }

    #[cfg(feature = "figure-pdf")]
    #[test]
    fn error_bar_pdf_export_uses_the_shared_vector_layout_and_new_file_policy() {
        let points = [
            ErrorBarPoint {
                x: 0.0,
                estimate: 1.0,
                lower: 0.5,
                upper: 1.5,
            },
            ErrorBarPoint {
                x: 1.0,
                estimate: 2.0,
                lower: 1.5,
                upper: 2.5,
            },
        ];
        let series = [ErrorBarSeries::new(
            "Estimate",
            &points,
            SeriesStyle::MONOCHROME,
        )];
        let dimensions = FigureDimensions::new(210.0, 148.0);
        let pdf = error_bar_series_pdf(&series, dimensions, fixture_labels()).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let content = String::from_utf8_lossy(&pdf);
        assert!(content.contains("/MediaBox"));
        assert!(!content.contains("/Subtype /Image"));

        let positive = [
            ErrorBarPoint {
                x: 0.5,
                estimate: 1.5,
                lower: 1.0,
                upper: 2.0,
            },
            ErrorBarPoint {
                x: 2.0,
                estimate: 3.0,
                lower: 2.5,
                upper: 3.5,
            },
        ];
        let configured_series = [ErrorBarSeries::new(
            "Log dose",
            &positive,
            SeriesStyle::MONOCHROME,
        )];
        let config = FigureConfig {
            x_scale: AxisScale::Log10,
            tick_count: 3,
            ..FigureConfig::default()
        };
        let configured_pdf = error_bar_series_pdf_configured(
            &configured_series,
            dimensions,
            fixture_labels(),
            config,
        )
        .unwrap();
        assert!(configured_pdf.starts_with(b"%PDF-"));
        let configured_content = String::from_utf8_lossy(&configured_pdf);
        assert!(configured_content.contains("/MediaBox"));
        assert!(!configured_content.contains("/Subtype /Image"));

        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("uncertainty.pdf");
        export_error_bar_series_pdf(&output, &series, dimensions, fixture_labels()).unwrap();
        assert_eq!(std::fs::read(&output).unwrap(), pdf);
        assert!(
            export_error_bar_series_pdf(&output, &series, dimensions, fixture_labels()).is_err()
        );
        let configured_output = directory.path().join("configured-uncertainty.pdf");
        export_error_bar_series_pdf_configured(
            &configured_output,
            &configured_series,
            dimensions,
            fixture_labels(),
            config,
        )
        .unwrap();
        assert_eq!(std::fs::read(&configured_output).unwrap(), configured_pdf);
        assert!(export_error_bar_series_pdf_configured(
            &configured_output,
            &configured_series,
            dimensions,
            fixture_labels(),
            config
        )
        .is_err());
    }

    #[cfg(feature = "figure-pdf")]
    #[test]
    fn scalar_colorbar_exports_to_vector_pdf_without_overwriting() {
        let points = [
            ColorMappedPoint {
                x: 0.0,
                y: 0.0,
                value: 1.0,
            },
            ColorMappedPoint {
                x: 1.0,
                y: 2.0,
                value: 4.0,
            },
            ColorMappedPoint {
                x: 2.0,
                y: 1.0,
                value: 7.0,
            },
        ];
        let colorbar = ColorbarConfig {
            palette: palette("cividis").unwrap(),
            label: "Measured value",
            minimum: None,
            maximum: None,
            center: None,
            tick_count: 4,
            tick_format: TickFormat::Fixed { decimals: 1 },
        };
        let dimensions = FigureDimensions::new(180.0, 120.0);
        let pdf = color_mapped_scatter_pdf(
            &points,
            dimensions,
            FigureLabels {
                title: "Scalar field",
                x_axis: "X (m)",
                y_axis: "Y (m)",
            },
            ColorMappedScatterConfig::default(),
            colorbar,
        )
        .unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let content = String::from_utf8_lossy(&pdf);
        assert!(content.contains("/MediaBox"));
        assert!(!content.contains("/Subtype /Image"));

        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("scalar.pdf");
        export_color_mapped_scatter_pdf(
            &output,
            &points,
            dimensions,
            FigureLabels {
                title: "Scalar field",
                x_axis: "X (m)",
                y_axis: "Y (m)",
            },
            ColorMappedScatterConfig::default(),
            colorbar,
        )
        .unwrap();
        assert_eq!(std::fs::read(&output).unwrap(), pdf);
        assert!(export_color_mapped_scatter_pdf(
            &output,
            &points,
            dimensions,
            FigureLabels {
                title: "Scalar field",
                x_axis: "X (m)",
                y_axis: "Y (m)",
            },
            ColorMappedScatterConfig::default(),
            colorbar,
        )
        .is_err());
    }

    #[cfg(feature = "figure-pdf")]
    #[test]
    fn pdf_export_rejects_nonfinite_and_unbounded_physical_dimensions() {
        for dimensions in [
            FigureDimensions::new(f64::NAN, 100.0),
            FigureDimensions::new(100.0, f64::INFINITY),
            FigureDimensions::new(1.0, 100.0),
            FigureDimensions::new(100.0, 2000.0),
        ] {
            assert!(dimensions.css_pixels().is_err());
        }
    }
}
