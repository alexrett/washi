//! Mermaid diagrams and LaTeX math to self-contained SVG, without a browser
//! or JavaScript. Results are cached by input, since the editor asks again
//! on every frame.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

use merman::{OperationControl, RenderOutput, RenderRequest, Renderer, SvgRequest};

/// A rendered picture. Sizes are in CSS pixels for diagrams and in em for
/// math (so math follows the text size).
#[derive(Clone, Debug, PartialEq)]
pub struct Rendered {
    pub svg: Arc<str>,
    pub width: f32,
    pub height: f32,
    /// Math only: how far the picture reaches below the text baseline, in em.
    pub depth: f32,
}

pub type RenderResult = Arc<Result<Rendered, String>>;

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
enum Kind {
    Mermaid,
    MathBlock,
    MathInline,
}

const CACHE_LIMIT: usize = 512;

fn cache() -> &'static Mutex<HashMap<u64, RenderResult>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, RenderResult>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

fn cached(kind: Kind, source: &str, variant: &str, render: impl FnOnce() -> Result<Rendered, String>) -> RenderResult {
    let mut hasher = DefaultHasher::new();
    (kind, source, variant).hash(&mut hasher);
    let key = hasher.finish();
    if let Some(hit) = cache().lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
        return hit.clone();
    }
    let result = Arc::new(render());
    let mut map = cache().lock().unwrap_or_else(|e| e.into_inner());
    if map.len() >= CACHE_LIMIT {
        map.clear();
    }
    map.insert(key, result.clone());
    result
}

/// A Mermaid diagram as SVG. `dark` picks Mermaid's dark theme unless the
/// source sets its own with an `%%{init}%%` directive.
pub fn mermaid(source: &str, dark: bool) -> RenderResult {
    cached(Kind::Mermaid, source, if dark { "dark" } else { "light" }, || {
        let text = if dark && !source.contains("%%{") {
            format!("%%{{init: {{\"theme\": \"dark\"}}}}%%\n{source}")
        } else {
            source.to_string()
        };
        let mut request = SvgRequest::default();
        // No HTML labels (<foreignObject>): plain SVG any renderer can draw.
        request.pipeline = Some(merman::svg::SvgPipeline::resvg_safe());
        let output = Renderer::new()
            .render(RenderRequest::svg(&text, OperationControl::new(), request))
            .map_err(|e| e.to_string())?;
        let RenderOutput::Svg(Some(svg)) = output else {
            return Err("Не похоже на диаграмму Mermaid".into());
        };
        let svg = svg.svg().to_string();
        let (width, height) = svg_size(&svg).ok_or("SVG без размера")?;
        Ok(Rendered {
            svg: svg.into(),
            width,
            height,
            depth: 0.,
        })
    })
}

/// LaTeX math as SVG, glyphs as outlines. `color` is a CSS color like
/// `#1f2328`.
pub fn math(tex: &str, display: bool, color: &str) -> RenderResult {
    let kind = if display { Kind::MathBlock } else { Kind::MathInline };
    cached(kind, tex, color, || render_math(tex, display, color))
}

/// User units per em in the produced SVG; sizes are reported in em.
const EM: f64 = 40.0;

fn render_math(tex: &str, display: bool, color: &str) -> Result<Rendered, String> {
    use ratex_layout::{LayoutOptions, layout, to_display_list, validate_layout};
    use ratex_types::{color::Color, math_style::MathStyle};

    let ast = ratex_parser::parser::parse(tex.trim()).map_err(|e| e.to_string())?;
    let style = if display { MathStyle::Display } else { MathStyle::Text };
    let color = Color::parse(color).ok_or_else(|| format!("bad color {color}"))?;
    let options = LayoutOptions::default().with_style(style).with_color(color);
    let lbox = layout(&ast, &options);
    validate_layout(&lbox)?;
    let list = to_display_list(&lbox);
    let padding = 2.0;
    let svg = ratex_svg::render_to_svg(
        &list,
        &ratex_svg::SvgOptions {
            font_size: EM,
            padding,
            embed_glyphs: true,
            ..Default::default()
        },
    );
    let pad_em = (padding / EM) as f32;
    Ok(Rendered {
        svg: svg.into(),
        width: list.width as f32 + 2. * pad_em,
        height: (list.height + list.depth) as f32 + 2. * pad_em,
        depth: list.depth as f32 + pad_em,
    })
}

/// Intrinsic size of an SVG: its `viewBox`, else numeric `width`/`height`.
fn svg_size(svg: &str) -> Option<(f32, f32)> {
    let root = &svg[svg.find("<svg")?..];
    let root = &root[..root.find('>')?];
    let attr = |name: &str| -> Option<&str> {
        let at = root.find(&format!(" {name}=\""))? + name.len() + 3;
        Some(&root[at..at + root[at..].find('"')?])
    };
    if let Some(view_box) = attr("viewBox") {
        let nums: Vec<f32> = view_box
            .split(|c: char| c == ' ' || c == ',')
            .filter_map(|s| s.parse().ok())
            .collect();
        if let [_, _, w, h] = nums[..]
            && w > 0.
            && h > 0.
        {
            return Some((w, h));
        }
    }
    let num = |s: &str| s.trim_end_matches("px").parse::<f32>().ok();
    Some((num(attr("width")?)?, num(attr("height")?)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_flowchart() {
        let out = mermaid("graph TD\n  A[Начало] --> B{Решение}\n  B -->|да| C[Готово]\n", false);
        let rendered = out.as_ref().as_ref().expect("renders");
        assert!(rendered.svg.contains("<svg"));
        assert!(!rendered.svg.contains("foreignObject"), "must be plain SVG");
        assert!(rendered.width > 10. && rendered.height > 10.);
    }

    #[test]
    fn renders_sequence_dark() {
        let out = mermaid("sequenceDiagram\n  Alice->>Bob: Привет\n  Bob-->>Alice: Ок\n", true);
        assert!(out.as_ref().is_ok(), "{out:?}");
    }

    #[test]
    fn bad_mermaid_is_an_error() {
        assert!(mermaid("это не диаграмма", false).as_ref().is_err());
    }

    #[test]
    fn renders_math() {
        let out = math(r"\int_0^1 x^2\,dx = \frac{1}{3}", true, "#1f2328");
        let rendered = out.as_ref().as_ref().expect("renders");
        assert!(rendered.svg.contains("<path"), "glyphs are outlines");
        assert!(!rendered.svg.contains("<text"), "no font-dependent text");
        assert!(rendered.width > 1. && rendered.height > 1.);
        let inline = math("E = mc^2", false, "#000");
        assert!(inline.as_ref().as_ref().unwrap().depth >= 0.);
    }

    #[test]
    fn renders_chemistry() {
        let out = math(r"\ce{2H2 + O2 -> 2H2O}", true, "#000");
        assert!(out.as_ref().as_ref().expect("mhchem").width > 1.);
    }

    #[test]
    fn bad_math_is_an_error() {
        assert!(math(r"\frac{1}{", true, "#000").as_ref().is_err());
    }

    #[test]
    fn caches() {
        let a = math("x^2", false, "#000");
        let b = math("x^2", false, "#000");
        assert!(Arc::ptr_eq(&a, &b));
    }
}
