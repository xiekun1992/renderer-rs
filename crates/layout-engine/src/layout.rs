use crate::css_parser::{ComputedStyle, CssStylesheet, CssRule};

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ImageRendering {
    #[default]
    Auto,
    CrispEdges,
    Pixelated,
    Smooth,
    HighQuality,
    OptimizeSpeed,
    OptimizeQuality,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ShapeRendering {
    #[default]
    Auto,
    OptimizeSpeed,
    CrispEdges,
    GeometricPrecision,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextRendering {
    #[default]
    Auto,
    OptimizeSpeed,
    OptimizeLegibility,
    GeometricPrecision,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaskImage {
    pub image: String,
    pub mode: String,
    pub position: Option<String>,
    pub size: Option<String>,
    pub repeat: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum WillChange {
    #[default]
    Auto,
    Contents,
    ScrollPosition,
    Transform,
    Opacity,
    Top,
    Left,
    Right,
    Bottom,
}

use crate::dom::{ElementData, Node, NodeType};
use crate::text_metrics::{measure_text, measure_text_wrapped_with_tab_size};
use crate::color::Color;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum VerticalAlign {
    #[default]
    Baseline,
    Top,
    Middle,
    Bottom,
    TextTop,
    TextBottom,
    Sub,
    Super,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum Visibility {
    #[default]
    Visible,
    Hidden,
    Collapse,
}

#[derive(Debug, Clone, PartialEq)]
#[derive(Default)]
pub enum MediaType {
    #[default]
    All,
    Screen,
    Print,
    Speech,
    Tv,
    Projection,
    Handheld,
    Braille,
    Embossed,
    Tty,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum MediaFeature {
    #[default]
    Width,
    Height,
    MinWidth,
    MaxWidth,
    MinHeight,
    MaxHeight,
    DeviceWidth,
    DeviceHeight,
    Orientation,
    AspectRatio,
    Color,
    ColorIndex,
    Monochrome,
    Resolution,
    Scan,
    Grid,
    PrefersColorScheme,
    PrefersReducedMotion,
    PrefersContrast,
    Hover,
    Pointer,
    AnyHover,
    AnyPointer,
    OverflowBlock,
    OverflowInline,
    Update,
    OverflowClipBox,
    PointerCoarse,
    AnyPointerCoarse,
    Scripting,
    InvertedColors,
    ForcedColors,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MediaCondition {
    Feature(MediaFeature, String, f32),
    And(Vec<MediaCondition>),
    Or(Vec<MediaCondition>),
    Not(Box<MediaCondition>),
}

#[derive(Debug, Clone)]
pub struct MediaQuery {
    pub media_type: Option<MediaType>,
    pub conditions: Vec<MediaCondition>,
    pub only: bool,
    pub not: bool,
}

impl MediaQuery {
    pub fn new() -> Self {
        Self {
            media_type: None,
            conditions: Vec::new(),
            only: false,
            not: false,
        }
    }

    pub fn matches(&self, viewport_width: f32, viewport_height: f32) -> bool {
        for condition in &self.conditions {
            if !self.evaluate_condition(condition, viewport_width, viewport_height) {
                return false;
            }
        }
        true
    }

    fn evaluate_condition(&self, condition: &MediaCondition, width: f32, height: f32) -> bool {
        match condition {
            MediaCondition::Feature(feature, op, value) => {
                self.evaluate_feature(feature, op, *value, width, height)
            }
            MediaCondition::And(conditions) => {
                conditions.iter().all(|c| self.evaluate_condition(c, width, height))
            }
            MediaCondition::Or(conditions) => {
                conditions.iter().any(|c| self.evaluate_condition(c, width, height))
            }
            MediaCondition::Not(cond) => {
                !self.evaluate_condition(cond.as_ref(), width, height)
            }
        }
    }

    fn evaluate_feature(&self, feature: &MediaFeature, _op: &str, value: f32, width: f32, height: f32) -> bool {
        match feature {
            MediaFeature::Width => self.compare_value(width, value, _op),
            MediaFeature::Height => self.compare_value(height, value, _op),
            MediaFeature::DeviceWidth => self.compare_value(width, value, _op),
            MediaFeature::DeviceHeight => self.compare_value(height, value, _op),
            MediaFeature::Orientation => {
                if value == 1.0 { width > height } else { height >= width }
            }
            MediaFeature::AspectRatio => (width / height) == value,
            MediaFeature::MinWidth => width >= value,
            MediaFeature::MaxWidth => width <= value,
            MediaFeature::MinHeight => height >= value,
            MediaFeature::MaxHeight => height <= value,
            _ => true
        }
    }

    fn compare_value(&self, actual: f32, expected: f32, op: &str) -> bool {
        match op {
            "=" | ":" => actual == expected,
            ">=" | "min-" => actual >= expected,
            "<=" | "max-" => actual <= expected,
            ">" => actual > expected,
            "<" => actual < expected,
            _ => actual == expected
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum BorderStyle {
    #[default]
    None,
    Solid,
    Dashed,
    Dotted,
    Double,
    Groove,
    Ridge,
    Inset,
    Outset,
    Hidden,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
    Justify,
    Start,
    End,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum WhiteSpace {
    #[default]
    Normal,
    Pre,
    Nowrap,
    PreWrap,
    PreLine,
    BreakSpaces,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum WordWrap {
    #[default]
    Normal,
    BreakWord,
    Anywhere,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextOverflow {
    #[default]
    Clip,
    Ellipsis,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ColumnFill {
    #[default]
    Balance,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum UserSelect {
    #[default]
    Auto,
    Text,
    None,
    Contain,
    All,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ColumnSpan {
    #[default]
    None,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum BreakBehavior {
    #[default]
    Auto,
    Avoid,
    AvoidPage,
    AvoidColumn,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum BoxDecorationBreak {
    #[default]
    Slice,
    Clone,
}

#[derive(Debug, Clone)]
pub struct ContainIntrinsicSize {
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl Default for ContainIntrinsicSize {
    fn default() -> Self {
        Self { width: None, height: None }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ContentVisibility {
    #[default]
    Visible,
    Hidden,
    Auto,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum WordBreakMode {
    #[default]
    Normal,
    BreakAll,
    BreakWord,
    KeepAll,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum HyphensMode {
    #[default]
    None,
    Manual,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextIndentMode {
    #[default]
    Normal,
    EachLine,
    Hanging,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextAlignLast {
    #[default]
    Auto,
    Left,
    Right,
    Center,
    Justify,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextJustify {
    #[default]
    None,
    Auto,
    InterWord,
    InterCharacter,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum UnicodeBidi {
    #[default]
    Normal,
    Embed,
    Isolate,
    BidiOverride,
    IsolateOverride,
    Plaintext,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum FontVariantCaps {
    #[default]
    Normal,
    SmallCaps,
    AllSmallCaps,
    PetiteCaps,
    AllPetiteCaps,
    Unicase,
    TitlingCaps,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum FontKerning {
    #[default]
    Auto,
    Normal,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum WritingMode {
    #[default]
    HorizontalTb,
    VerticalRl,
    VerticalLr,
    SidewaysRl,
    SidewaysLr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextOrientation {
    #[default]
    Mixed,
    Upright,
    Sideways,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum HangingPunctuation {
    #[default]
    None,
    First,
    Last,
    AllowEnd,
    Force,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum LineBreak {
    #[default]
    Auto,
    Loose,
    Normal,
    Strict,
    Anywhere,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextCombineUpright {
    #[default]
    None,
    All,
    Digits,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextDecorationLine {
    None,
    Underline,
    Overline,
    LineThrough,
    UnderlineOverline,
    UnderlineLineThrough,
    OverlineLineThrough,
}

impl Default for TextDecorationLine {
    fn default() -> Self {
        TextDecorationLine::None
    }
}



#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ObjectFit {
    #[default]
    Fill,
    Contain,
    Cover,
    None,
    ScaleDown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
}

#[derive(Debug, Clone)]
pub struct FilterValue {
    pub filter_type: String,
    pub value: f32,
}

#[derive(Debug, Clone, PartialEq)]
#[derive(Default)]
pub enum TransitionProperty {
    #[default]
    All,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TimingFunction {
    #[default]
    Linear,
    Ease,
    EaseIn,
    EaseOut,
    EaseInOut,
    StepStart,
    StepEnd,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum AnimationDirection {
    #[default]
    Normal,
    Reverse,
    Alternate,
    AlternateReverse,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum AnimationPlayState {
    #[default]
    Running,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum AnimationFillMode {
    #[default]
    None,
    Forwards,
    Backwards,
    Both,
    Initial,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum AnimationComposition {
    #[default]
    Replace,
    Add,
    Accumulate,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TransitionBehavior {
    #[default]
    Normal,
    Discrete,
    AllowDiscrete,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ForcedColorAdjust {
    #[default]
    Auto,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ColorScheme {
    #[default]
    Normal,
    Light,
    Dark,
    OnlyLight,
    OnlyDark,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ForcedColors {
    #[default]
    None,
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum Speak {
    #[default]
    Normal,
    None,
    SpellOut,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum SpeakAs {
    #[default]
    Normal,
    NoSpellOut,
    Digits,
    LiteralPunctuation,
    NoPunctuation,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum NavUp {
    #[default]
    Auto,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum Inert {
    #[default]
    False,
    True,
}

#[derive(Debug, Clone, PartialEq)]
#[derive(Default)]
pub enum PseudoElement {
    #[default]
    None,
    Before,
    After,
}

#[derive(Debug, Clone)]
pub struct PseudoElementData {
    pub element_type: PseudoElement,
    pub content: String,
    pub style: ComputedStyle,
}

#[derive(Debug, Clone)]
pub struct Keyframe {
    pub offset: f32,
    pub properties: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct AnimationKeyframes {
    pub name: String,
    pub keyframes: Vec<Keyframe>,
}

#[derive(Debug, Clone)]
pub struct AnimationState {
    pub animation_name: String,
    pub current_iteration: f32,
    pub elapsed_time: f32,
    pub is_playing: bool,
    pub is_reversed: bool,
    pub current_properties: HashMap<String, f32>,
}

#[derive(Debug, Clone)]
pub struct TransitionState {
    pub property: String,
    pub from_value: f32,
    pub to_value: f32,
    pub elapsed_time: f32,
    pub duration: f32,
    pub delay: f32,
    pub timing_function: TimingFunction,
    pub is_completed: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AccessibilityFeatures {
    pub role: Option<String>,
    pub aria_label: Option<String>,
    pub aria_describedby: Option<String>,
    pub aria_hidden: bool,
    pub tabindex: Option<i32>,
    pub content_visibility: ContentVisibility,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ScrollBehavior {
    #[default]
    Auto,
    Smooth,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum OverscrollBehavior {
    #[default]
    Auto,
    Contain,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ScrollSnapType {
    #[default]
    None,
    X,
    Y,
    Block,
    Inline,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ScrollSnapAlign {
    #[default]
    None,
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum BackgroundBlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
}


#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub translate_x: f32,
    pub translate_y: f32,
    pub rotate: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub skew_x: f32,
    pub skew_y: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            rotate: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            skew_x: 0.0,
            skew_y: 0.0,
        }
    }
}

impl Transform {
    pub fn new() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            rotate: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            skew_x: 0.0,
            skew_y: 0.0,
        }
    }
    
    pub fn is_identity(&self) -> bool {
        self.translate_x == 0.0
            && self.translate_y == 0.0
            && self.rotate == 0.0
            && self.scale_x == 1.0
            && self.scale_y == 1.0
            && self.skew_x == 0.0
            && self.skew_y == 0.0
    }
    
    pub fn has_transform(&self) -> bool {
        !self.is_identity()
    }
    
    pub fn apply_to_rect(&self, rect: &Rect) -> Rect {
        if self.is_identity() {
            return *rect;
        }
        
        let cx = rect.x + rect.width / 2.0;
        let cy = rect.y + rect.height / 2.0;
        
        let corners = [
            (rect.x, rect.y),
            (rect.x + rect.width, rect.y),
            (rect.x + rect.width, rect.y + rect.height),
            (rect.x, rect.y + rect.height),
        ];
        
        let transformed_corners: Vec<(f32, f32)> = corners
            .iter()
            .map(|(x, y)| {
                let mut tx = *x;
                let mut ty = *y;
                
                tx -= cx;
                ty -= cy;
                
                if self.rotate != 0.0 {
                    let rad = self.rotate.to_radians();
                    let cos = rad.cos();
                    let sin = rad.sin();
                    let new_x = tx * cos - ty * sin;
                    let new_y = tx * sin + ty * cos;
                    tx = new_x;
                    ty = new_y;
                }
                
                tx *= self.scale_x;
                ty *= self.scale_y;
                
                if self.skew_x != 0.0 || self.skew_y != 0.0 {
                    let skew_x_rad = self.skew_x.to_radians();
                    let skew_y_rad = self.skew_y.to_radians();
                    let new_x = tx + ty * skew_x_rad.tan();
                    let new_y = ty + tx * skew_y_rad.tan();
                    tx = new_x;
                    ty = new_y;
                }
                
                tx += cx;
                ty += cy;
                
                tx += self.translate_x;
                ty += self.translate_y;
                
                (tx, ty)
            })
            .collect();
        
        let min_x = transformed_corners.iter().map(|(x, _)| *x).fold(f32::INFINITY, f32::min);
        let max_x = transformed_corners.iter().map(|(x, _)| *x).fold(f32::NEG_INFINITY, f32::max);
        let min_y = transformed_corners.iter().map(|(_, y)| *y).fold(f32::INFINITY, f32::min);
        let max_y = transformed_corners.iter().map(|(_, y)| *y).fold(f32::NEG_INFINITY, f32::max);
        
        let new_width = max_x - min_x;
        let new_height = max_y - min_y;
        
        Rect::new(min_x, min_y, new_width, new_height)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayType {
    Block,
    Inline,
    InlineBlock,
    Flex,
    Grid,
    None,
    Table,
    TableRow,
    TableCell,
    TableCaption,
    TableRowGroup,
    TableHeaderGroup,
    TableFooterGroup,
    TableColumnGroup,
    TableColumn,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PositionType {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoxSizing {
    ContentBox,
    BorderBox,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum Overflow {
    #[default]
    Visible,
    Hidden,
    Scroll,
    Auto,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum FloatType {
    #[default]
    None,
    Left,
    Right,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ClearType {
    #[default]
    None,
    Left,
    Right,
    Both,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum BorderCollapse {
    #[default]
    Separate,
    Collapse,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum Contain {
    #[default]
    None,
    Layout,
    Paint,
    Size,
    Content,
    Strict,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum Resize {
    #[default]
    None,
    Both,
    Horizontal,
    Vertical,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum Isolation {
    #[default]
    Auto,
    Isolate,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum CaptionSide {
    #[default]
    Top,
    Bottom,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TableLayout {
    #[default]
    Auto,
    Fixed,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum EmptyCells {
    #[default]
    Show,
    Hide,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ListStyleType {
    None,
    #[default]
    Disc,
    Circle,
    Square,
    Decimal,
    DecimalLeadingZero,
    LowerRoman,
    UpperRoman,
    LowerAlpha,
    UpperAlpha,
    LowerGreek,
    LowerLatin,
    UpperLatin,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum ListStylePosition {
    Inside,
    #[default]
    Outside,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum TextTransform {
    #[default]
    None,
    Capitalize,
    Uppercase,
    Lowercase,
    FullWidth,
}


#[derive(Debug, Clone, PartialEq)]
pub enum GridTrackSize {
    Fixed(f32),
    Fr(f32),
    Auto,
    MinContent,
    MaxContent,
    Subgrid {
        parent_tracks: Vec<GridTrackSize>,
        gap: f32,
    },
}

#[derive(Debug, Clone)]
#[derive(Default)]
pub struct GridTemplate {
    pub columns: Vec<GridTrackSize>,
    pub rows: Vec<GridTrackSize>,
}


#[derive(Debug, Clone)]
pub struct GridItem {
    pub child_idx: usize,
    pub column_start: usize,
    pub column_end: usize,
    pub row_start: usize,
    pub row_end: usize,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum GridAutoFlow {
    #[default]
    Row,
    Column,
    Dense,
    RowDense,
    ColumnDense,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GridArea {
    pub name: String,
    pub column_start: usize,
    pub column_end: usize,
    pub row_start: usize,
    pub row_end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum FlexDirection {
    #[default]
    Row,
    RowReverse,
    Column,
    ColumnReverse,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum JustifyContent {
    #[default]
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum AlignItems {
    FlexStart,
    FlexEnd,
    Center,
    #[default]
    Stretch,
    Baseline,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum AlignContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    #[default]
    Stretch,
}


#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum FlexWrap {
    #[default]
    Nowrap,
    Wrap,
    WrapReverse,
}


#[derive(Debug, Clone, Default)]
pub struct Dimensions {
    pub width: f32,
    pub height: f32,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_height: Option<f32>,
    pub padding: EdgeValues,
    pub border: EdgeValues,
    pub margin: EdgeValues,
    pub position: Position,
    pub z_index: Option<i32>,
    pub aspect_ratio: Option<f32>,
    pub visibility: Visibility,
    pub opacity: f32,
    pub text_align: TextAlign,
    pub white_space: WhiteSpace,
    pub word_wrap: WordWrap,
    pub text_overflow: TextOverflow,
    pub column_count: Option<usize>,
    pub column_width: Option<f32>,
    pub column_gap: f32,
    pub column_rule_width: f32,
    pub column_fill: ColumnFill,
    pub column_span: ColumnSpan,
    pub transform: Transform,
    pub direction: Direction,
    pub object_fit: ObjectFit,
    pub border_collapse: BorderCollapse,
    pub border_spacing: f32,
    pub caption_side: CaptionSide,
    pub table_layout: TableLayout,
    pub empty_cells: EmptyCells,
    pub contain: Contain,
    pub resize: Resize,
    pub isolation: Isolation,
    pub break_before: BreakBehavior,
    pub break_after: BreakBehavior,
    pub break_inside: BreakBehavior,
    pub box_decoration_break: BoxDecorationBreak,
    pub contain_intrinsic_size: ContainIntrinsicSize,
    pub content_visibility: ContentVisibility,
    pub line_height: Option<f32>,
    pub word_break: WordBreakMode,
    pub hyphens: HyphensMode,
    pub text_indent_mode: TextIndentMode,
    pub text_align_last: TextAlignLast,
    pub text_justify: TextJustify,
    pub unicode_bidi: UnicodeBidi,
    pub font_variant_caps: FontVariantCaps,
    pub font_kerning: FontKerning,
    pub writing_mode: WritingMode,
    pub text_orientation: TextOrientation,
    pub hanging_punctuation: HangingPunctuation,
    pub line_break: LineBreak,
    pub text_combine_upright: TextCombineUpright,
    pub text_decoration_line: TextDecorationLine,
    pub text_decoration_color: Color,
    pub text_decoration_style: BorderStyle,
    pub vertical_align: VerticalAlign,
    pub text_indent: f32,
    pub border_radius: BorderRadius,
    pub box_shadows: Vec<BoxShadow>,
    pub list_style_type: ListStyleType,
    pub list_style_position: ListStylePosition,
    pub text_transform: TextTransform,
    pub tab_size: f32,
    pub outline: Outline,
    pub user_select: UserSelect,
    pub mix_blend_mode: BlendMode,
    pub background_blend_mode: BackgroundBlendMode,
    pub scroll_behavior: ScrollBehavior,
    pub overscroll_behavior: OverscrollBehavior,
    pub scroll_snap_type: ScrollSnapType,
    pub scroll_snap_align: ScrollSnapAlign,
    pub image_rendering: ImageRendering,
    pub shape_rendering: ShapeRendering,
    pub text_rendering: TextRendering,
    pub mask_image: Option<MaskImage>,
    pub will_change: WillChange,
    pub transition_property: TransitionProperty,
    pub transition_duration: f32,
    pub transition_delay: f32,
    pub transition_timing_function: TimingFunction,
    pub animation_name: String,
    pub animation_duration: f32,
    pub animation_delay: f32,
    pub animation_iteration_count: f32,
    pub animation_direction: AnimationDirection,
    pub animation_fill_mode: AnimationFillMode,
    pub animation_play_state: AnimationPlayState,
    pub animation_timing_function: TimingFunction,
    pub animation_composition: AnimationComposition,
    pub animation_behavior: TransitionBehavior,
    pub forced_color_adjust: ForcedColorAdjust,
    pub color_scheme: ColorScheme,
    pub forced_colors: ForcedColors,
    pub speak: Speak,
    pub speak_as: SpeakAs,
    pub nav_up: NavUp,
    pub inert: Inert,
    pub accessibility_features: AccessibilityFeatures,
    pub pseudo_before: Option<PseudoElementData>,
    pub pseudo_after: Option<PseudoElementData>,
    pub filters: Vec<FilterValue>,
    pub backdrop_filters: Vec<FilterValue>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Position {
    pub top: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    pub left: Option<f32>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EdgeValues {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    pub top_auto: bool,
    pub right_auto: bool,
    pub bottom_auto: bool,
    pub left_auto: bool,
    pub top_percent: bool,
    pub right_percent: bool,
    pub bottom_percent: bool,
    pub left_percent: bool,
}

impl EdgeValues {
    pub fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self { top, right, bottom, left, top_auto: false, right_auto: false, bottom_auto: false, left_auto: false, top_percent: false, right_percent: false, bottom_percent: false, left_percent: false }
    }

    pub fn all(value: f32) -> Self {
        Self::new(value, value, value, value)
    }

    pub fn horizontal(&self) -> f32 {
        self.left + self.right
    }

    pub fn vertical(&self) -> f32 {
        self.top + self.bottom
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BorderRadius {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

impl BorderRadius {
    pub fn new(top_left: f32, top_right: f32, bottom_right: f32, bottom_left: f32) -> Self {
        Self { top_left, top_right, bottom_right, bottom_left }
    }

    pub fn all(value: f32) -> Self {
        Self::new(value, value, value, value)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BoxShadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur_radius: f32,
    pub spread_radius: f32,
    pub color_r: f32,
    pub color_g: f32,
    pub color_b: f32,
    pub color_a: f32,
    pub inset: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Outline {
    pub width: f32,
    pub style: OutlineStyle,
    pub color_r: f32,
    pub color_g: f32,
    pub color_b: f32,
    pub color_a: f32,
    pub offset: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[derive(Default)]
pub enum OutlineStyle {
    #[default]
    None,
    Solid,
    Dotted,
    Dashed,
    Double,
    Groove,
    Ridge,
    Inset,
    Outset,
}


#[derive(Debug, Clone, Copy)]
pub struct FlexItem {
    pub child_idx: usize,
    pub main_size: f32,
    pub cross_size: f32,
    pub main_margin: f32,
    pub cross_margin_before: f32,
    pub cross_margin_after: f32,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub base_size: f32,
    pub order: i32,
    pub align_self: Option<AlignItems>,
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x
            && x <= self.x + self.width
            && y >= self.y
            && y <= self.y + self.height
    }
}

#[derive(Debug, Clone)]
pub struct LayoutBox {
    pub box_type: BoxType,
    pub dimensions: Dimensions,
    pub content_rect: Rect,
    pub children: Vec<LayoutBox>,
    pub style: ComputedStyle,
}

#[derive(Debug, Clone)]
pub enum BoxType {
    BlockNode(ElementData),
    InlineNode(ElementData),
    AnonymousBlock { text: String },
}

impl LayoutBox {
    pub fn new(box_type: BoxType, style: ComputedStyle) -> Self {
        Self {
            box_type,
            dimensions: Dimensions::default(),
            content_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            children: Vec::new(),
            style,
        }
    }

    pub fn get_element(&self) -> Option<&ElementData> {
        match &self.box_type {
            BoxType::BlockNode(elem) | BoxType::InlineNode(elem) => Some(elem),
            BoxType::AnonymousBlock { .. } => None,
        }
    }
}

pub struct LayoutEngine {
    viewport_width: f32,
    viewport_height: f32,
    active_media_queries: Vec<(MediaQuery, Vec<CssRule>)>,
    animation_keyframes: HashMap<String, AnimationKeyframes>,
    active_animations: Vec<AnimationState>,
    active_transitions: Vec<TransitionState>,
}

impl LayoutEngine {
    pub fn new(viewport_width: f32, viewport_height: f32) -> Self {
        Self {
            viewport_width,
            viewport_height,
            active_media_queries: Vec::new(),
            animation_keyframes: HashMap::new(),
            active_animations: Vec::new(),
            active_transitions: Vec::new(),
        }
    }

    pub fn parse_media_query(query_str: &str) -> Option<MediaQuery> {
        let query = query_str.trim();
        
        if query.is_empty() {
            return None;
        }

        let mut media_query = MediaQuery::new();
        let mut rest = query;

        if rest.starts_with("only ") {
            media_query.only = true;
            rest = &rest[5..];
        } else if rest.starts_with("not ") {
            media_query.not = true;
            rest = &rest[4..];
        }

        let parts: Vec<&str> = rest.split_whitespace().collect();
        
        if !parts.is_empty() {
            match parts[0] {
                "all" => media_query.media_type = Some(MediaType::All),
                "screen" => media_query.media_type = Some(MediaType::Screen),
                "print" => media_query.media_type = Some(MediaType::Print),
                "speech" => media_query.media_type = Some(MediaType::Speech),
                _ => {}
            }
        }

        for part in &parts[1..] {
            if part.contains('(') && part.contains(')') {
                if let Some(condition) = Self::parse_media_condition(part) {
                    media_query.conditions.push(condition);
                }
            }
        }

        Some(media_query)
    }

    fn parse_media_condition(condition_str: &str) -> Option<MediaCondition> {
        let condition = condition_str.trim();

        if condition.contains(" and ") || condition.contains(" and(") {
            let parts: Vec<&str> = condition.split("and").collect();
            let conditions: Vec<MediaCondition> = parts.iter()
                .filter_map(|p| Self::parse_single_condition(p.trim()))
                .collect();
            return Some(MediaCondition::And(conditions));
        }

        if condition.contains(",") {
            let parts: Vec<&str> = condition.split(',').collect();
            let conditions: Vec<MediaCondition> = parts.iter()
                .filter_map(|p| Self::parse_single_condition(p.trim()))
                .collect();
            return Some(MediaCondition::Or(conditions));
        }

        Self::parse_single_condition(condition)
    }

    fn parse_single_condition(cond: &str) -> Option<MediaCondition> {
        let cond = cond.trim().trim_start_matches('(').trim_end_matches(')');
        
        if cond.starts_with("not ") {
            if let Some(inner) = Self::parse_single_condition(&cond[4..]) {
                return Some(MediaCondition::Not(Box::new(inner)));
            }
        }

        if let Some(paren_start) = cond.find('(') {
            if let Some(paren_end) = cond.find(')') {
                let feature_name = &cond[..paren_start];
                let value_str = &cond[paren_start + 1..paren_end];
                
                let (feature, op, value) = Self::parse_feature_value(feature_name, value_str)?;
                return Some(MediaCondition::Feature(feature, op, value));
            }
        }

        None
    }

    fn parse_feature_value(feature_name: &str, value_str: &str) -> Option<(MediaFeature, String, f32)> {
        let feature = match feature_name.trim() {
            "min-width" | "width" => MediaFeature::MinWidth,
            "max-width" => MediaFeature::MaxWidth,
            "width" => MediaFeature::Width,
            "min-height" | "height" => MediaFeature::MinHeight,
            "max-height" => MediaFeature::MaxHeight,
            "height" => MediaFeature::Height,
            "orientation" => MediaFeature::Orientation,
            "aspect-ratio" => MediaFeature::AspectRatio,
            "prefers-color-scheme" => MediaFeature::PrefersColorScheme,
            "prefers-reduced-motion" => MediaFeature::PrefersReducedMotion,
            _ => return None
        };

        let value_str = value_str.trim();
        let (op, num_str) = if value_str.starts_with(">=") {
            (">=", &value_str[2..])
        } else if value_str.starts_with("<=") {
            ("<=", &value_str[2..])
        } else if value_str.starts_with('>') {
            (">", &value_str[1..])
        } else if value_str.starts_with('<') {
            ("<", &value_str[1..])
        } else {
            ("=", value_str)
        };

        let value = num_str.trim().trim_end_matches("px")
            .parse::<f32>()
            .unwrap_or_else(|_| {
                match num_str.trim() {
                    "landscape" => 1.0,
                    "portrait" => 0.0,
                    "light" | "no-preference" => 0.0,
                    "dark" => 1.0,
                    "reduce" | "no-preference" => 0.0,
                    _ => 0.0
                }
            });

        Some((feature, op.to_string(), value))
    }

    pub fn evaluate_media_queries(&mut self, stylesheet: &CssStylesheet) -> Vec<CssRule> {
        let mut matched_rules = Vec::new();

        for rule in &stylesheet.rules {
            for selector in &rule.selectors {
                if selector.starts_with("@media") {
                    if let Some(query) = Self::parse_media_query(&selector[6..]) {
                        if query.matches(self.viewport_width, self.viewport_height) {
                            matched_rules.push(rule.clone());
                            self.active_media_queries.push((query, vec![rule.clone()]));
                        }
                    }
                } else {
                    matched_rules.push(rule.clone());
                }
            }
        }

        matched_rules
    }

    pub fn parse_keyframes(&mut self, css: &str) {
        let lines: Vec<&str> = css.lines().collect();
        let mut in_keyframes = false;
        let mut current_name = String::new();
        let mut current_keyframes: Vec<Keyframe> = Vec::new();

        for line in &lines {
            let trimmed = line.trim();

            if trimmed.starts_with("@keyframes") {
                if let Some(name) = trimmed.trim_start_matches("@keyframes").trim().strip_suffix('{') {
                    current_name = name.to_string();
                    in_keyframes = true;
                    current_keyframes.clear();
                }
                continue;
            }

            if in_keyframes && trimmed == "}" {
                if !current_name.is_empty() && !current_keyframes.is_empty() {
                    self.animation_keyframes.insert(current_name.clone(), AnimationKeyframes {
                        name: current_name.clone(),
                        keyframes: current_keyframes.clone(),
                    });
                }
                in_keyframes = false;
                current_name.clear();
                current_keyframes.clear();
                continue;
            }

            if in_keyframes && (trimmed.contains("from") || trimmed.contains("to") || trimmed.contains('%')) {
                let keyframe = Self::parse_single_keyframe(trimmed);
                if let Some(kf) = keyframe {
                    current_keyframes.push(kf);
                }
            }
        }

        if !current_name.is_empty() && !current_keyframes.is_empty() {
                self.animation_keyframes.insert(current_name.clone(), AnimationKeyframes {
                    name: current_name,
                keyframes: current_keyframes,
            });
        }
    }

    fn parse_single_keyframe(keyframe_str: &str) -> Option<Keyframe> {
        let keyframe_str = keyframe_str.trim();

        let offset = if keyframe_str.starts_with("from") {
            0.0
        } else if keyframe_str.starts_with("to") {
            1.0
        } else if let Some(percent_pos) = keyframe_str.find('%') {
            let percent_str = &keyframe_str[..percent_pos];
            match percent_str.trim().parse::<f32>() {
                Ok(val) => val / 100.0,
                Err(_) => return None
            }
        } else {
            return None
        };

        if let Some(brace_start) = keyframe_str.find('{') {
            if let Some(brace_end) = keyframe_str.rfind('}') {
                let properties_str = &keyframe_str[brace_start + 1..brace_end];
                let mut properties = HashMap::new();

                for prop in properties_str.split(';') {
                    let prop = prop.trim();
                    if let Some(colon_pos) = prop.find(':') {
                        let property = prop[..colon_pos].trim().to_string();
                        let value = prop[colon_pos + 1..].trim().to_string();
                        if !property.is_empty() && !value.is_empty() {
                            properties.insert(property, value);
                        }
                    }
                }

                return Some(Keyframe { offset, properties })
            }
        }

        None
    }

    pub fn start_animation(&mut self, animation_name: &str, duration_ms: f32, delay_ms: f32) -> Option<AnimationState> {
        if let Some(keyframes) = self.animation_keyframes.get(animation_name) {
            let state = AnimationState {
                animation_name: animation_name.to_string(),
                current_iteration: 0.0,
                elapsed_time: -delay_ms,
                is_playing: delay_ms <= 0.0,
                is_reversed: false,
                current_properties: HashMap::new(),
            };

            self.active_animations.push(state.clone());
            Some(state)
        } else {
            None
        }
    }

    pub fn update_animation(&mut self, delta_time_ms: f32) {
        let keyframes_clone = self.animation_keyframes.clone();
        let mut animation_updates: Vec<(usize, HashMap<String, f32>)> = Vec::new();

        for (idx, anim) in self.active_animations.iter_mut().enumerate() {
            if !anim.is_playing {
                continue;
            }

            anim.elapsed_time += delta_time_ms;

            if let Some(keyframes) = keyframes_clone.get(&anim.animation_name) {
                if !keyframes.keyframes.is_empty() {
                    let total_duration = keyframes.keyframes.last()
                        .map(|kf| kf.offset * 1000.0)
                        .unwrap_or(1000.0);

                    while anim.elapsed_time >= total_duration {
                        anim.elapsed_time -= total_duration;
                        anim.current_iteration += 1.0;

                        if anim.current_iteration >= 2.0 {
                            break;
                        }
                    }

                    let progress = anim.elapsed_time / total_duration.clamp(0.001, f32::MAX);
                    let interpolated = Self::interpolate_keyframes_static(&keyframes.keyframes, progress);
                    animation_updates.push((idx, interpolated));
                }
            }
        }

        for (idx, properties) in animation_updates {
            if let Some(anim) = self.active_animations.get_mut(idx) {
                anim.current_properties = properties;
            }
        }
    }

    fn interpolate_keyframes_static(keyframes: &[Keyframe], progress: f32) -> HashMap<String, f32> {
        let mut result = HashMap::new();

        if keyframes.len() == 1 {
            for (prop, value) in &keyframes[0].properties {
                if let Ok(val) = value.parse::<f32>() {
                    result.insert(prop.clone(), val);
                }
            }
            return result;
        }

        let mut prev_idx = 0;
        let mut next_idx = keyframes.len() - 1;

        for (i, kf) in keyframes.iter().enumerate() {
            if kf.offset <= progress {
                prev_idx = i;
            }
            if kf.offset >= progress && i < next_idx {
                next_idx = i;
            }
        }

        let prev_kf = &keyframes[prev_idx];
        let next_kf = &keyframes[next_idx];

        let range = next_kf.offset - prev_kf.offset;
        let local_progress = if range > 0.001 {
            (progress - prev_kf.offset) / range
        } else {
            0.0
        }.clamp(0.0, 1.0);

        let all_properties: std::collections::HashSet<&String> = prev_kf.properties.keys()
            .chain(next_kf.properties.keys())
            .collect();

        for prop in all_properties {
            let prev_val = prev_kf.properties.get(prop)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0);
            let next_val = next_kf.properties.get(prop)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(prev_val);

            result.insert(prop.clone(), prev_val + (next_val - prev_val) * local_progress);
        }

        result
    }

    fn interpolate_keyframes(&self, keyframes: &[Keyframe], progress: f32) -> HashMap<String, f32> {
        let mut result = HashMap::new();

        if keyframes.len() == 1 {
            for (prop, value) in &keyframes[0].properties {
                if let Ok(val) = value.parse::<f32>() {
                    result.insert(prop.clone(), val);
                }
            }
            return result;
        }

        let mut prev_idx = 0;
        let mut next_idx = keyframes.len() - 1;

        for (i, kf) in keyframes.iter().enumerate() {
            if kf.offset <= progress {
                prev_idx = i;
            }
            if kf.offset >= progress && i < next_idx {
                next_idx = i;
            }
        }

        let prev_kf = &keyframes[prev_idx];
        let next_kf = &keyframes[next_idx];

        let range = next_kf.offset - prev_kf.offset;
        let local_progress = if range > 0.001 {
            (progress - prev_kf.offset) / range
        } else {
            0.0
        }.clamp(0.0, 1.0);

        let all_properties: std::collections::HashSet<&String> = prev_kf.properties.keys()
            .chain(next_kf.properties.keys())
            .collect();

        for prop in all_properties {
            let prev_val = prev_kf.properties.get(prop)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0);
            let next_val = next_kf.properties.get(prop)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(prev_val);

            result.insert(prop.clone(), prev_val + (next_val - prev_val) * local_progress);
        }

        result
    }

    pub fn stop_animation(&mut self, animation_name: &str) {
        self.active_animations.retain(|a| a.animation_name != animation_name);
    }

    pub fn pause_animation(&mut self, animation_name: &str) {
        for anim in &mut self.active_animations {
            if anim.animation_name == animation_name {
                anim.is_playing = false;
            }
        }
    }

    pub fn resume_animation(&mut self, animation_name: &str) {
        for anim in &mut self.active_animations {
            if anim.animation_name == animation_name {
                anim.is_playing = true;
            }
        }
    }

    pub fn get_animation_state(&self, animation_name: &str) -> Option<&AnimationState> {
        self.active_animations.iter().find(|a| a.animation_name == animation_name)
    }

    pub fn start_transition(&mut self, property: String, from_value: f32, to_value: f32,
                           duration: f32, delay: f32, timing_function: TimingFunction) {
        let transition = TransitionState {
            property,
            from_value,
            to_value,
            elapsed_time: 0.0,
            duration,
            delay,
            timing_function,
            is_completed: false,
        };
        self.active_transitions.push(transition);
    }

    pub fn update_transitions(&mut self, delta_time_ms: f32) -> HashMap<String, f32> {
        let mut result = HashMap::new();

        for transition in &mut self.active_transitions {
            if transition.is_completed {
                continue;
            }

            transition.elapsed_time += delta_time_ms;

            if transition.elapsed_time < transition.delay {
                continue;
            }

            let adjusted_time = transition.elapsed_time - transition.delay;
            let progress = (adjusted_time / transition.duration).clamp(0.0, 1.0);

            let eased_progress = Self::apply_timing_function(progress, transition.timing_function);
            let current_value = transition.from_value +
                (transition.to_value - transition.from_value) * eased_progress;

            result.insert(transition.property.clone(), current_value);

            if progress >= 1.0 {
                transition.is_completed = true;
                result.insert(transition.property.clone(), transition.to_value);
            }
        }

        self.active_transitions.retain(|t| !t.is_completed);
        result
    }

    pub fn stop_transition(&mut self, property: &str) {
        self.active_transitions.retain(|t| t.property != property);
    }

    pub fn stop_all_transitions(&mut self) {
        self.active_transitions.clear();
    }

    pub fn apply_timing_function(progress: f32, timing_fn: TimingFunction) -> f32 {
        match timing_fn {
            TimingFunction::Linear => progress,
            TimingFunction::Ease => {
                let t = progress;
                t * t * (3.0 - 2.0 * t)
            }
            TimingFunction::EaseIn => progress * progress,
            TimingFunction::EaseOut => {
                let t = 1.0 - progress;
                1.0 - t * t
            }
            TimingFunction::EaseInOut => {
                let t = progress * 2.0;
                if t < 1.0 {
                    0.5 * t * t
                } else {
                    let m = t - 1.0;
                    -0.5 * (m * m - 2.0)
                }
            }
            TimingFunction::StepStart => {
                if progress < 1.0 { 0.0 } else { 1.0 }
            }
            TimingFunction::StepEnd => {
                if progress < 1.0 { 1.0 } else { 0.0 }
            }
        }
    }

    pub fn smooth_scroll_to(&self, target_x: f32, target_y: f32, duration_ms: f32) -> Vec<(f32, f32)> {
        let mut positions = Vec::new();
        let steps = (duration_ms / 16.0).ceil() as usize;
        
        for step in 0..=steps {
            let progress = step as f32 / (steps as f32).clamp(1.0, f32::MAX);
            let eased_progress = Self::apply_timing_function(progress, TimingFunction::EaseInOut);
            
            let current_x = target_x * eased_progress;
            let current_y = target_y * eased_progress;
            
            positions.push((current_x, current_y));
        }

        positions
    }

    pub fn scroll_into_view(&self, element_bounds: (f32, f32, f32, f32), container_bounds: (f32, f32, f32, f32)) -> Option<(f32, f32)> {
        let (elem_x, elem_y, elem_width, elem_height) = element_bounds;
        let (cont_x, cont_y, cont_width, cont_height) = container_bounds;

        let mut scroll_x = 0.0f32;
        let mut scroll_y = 0.0f32;

        if elem_x < cont_x {
            scroll_x = elem_x - cont_x;
        } else if elem_x + elem_width > cont_x + cont_width {
            scroll_x = elem_x + elem_width - (cont_x + cont_width);
        }

        if elem_y < cont_y {
            scroll_y = elem_y - cont_y;
        } else if elem_y + elem_height > cont_y + cont_height {
            scroll_y = elem_y + elem_height - (cont_y + cont_height);
        }

        if scroll_x.abs() > 0.001 || scroll_y.abs() > 0.001 {
            Some((scroll_x, scroll_y))
        } else {
            None
        }
    }

    pub fn snap_to_position(&self, position: f32, container_size: f32, item_size: f32, align: ScrollSnapAlign) -> f32 {
        match align {
            ScrollSnapAlign::Start => {
                (position / item_size).floor() * item_size
            }
            ScrollSnapAlign::End => {
                ((position + container_size) / item_size).floor() * item_size - container_size + item_size
            }
            ScrollSnapAlign::Center => {
                let center_pos = position + container_size / 2.0;
                let snapped_center = (center_pos / item_size).round() * item_size;
                snapped_center - container_size / 2.0
            }
            ScrollSnapAlign::None => position
        }
    }

    pub fn layout(&self, root: &Node, stylesheet: &CssStylesheet) -> LayoutBox {
        let scrollbar_width = 16.0;
        let containing_block = Rect::new(
            0.0,
            0.0,
            self.viewport_width,
            self.viewport_height,
        );

        let mut layout_root = self.build_layout_tree(root, stylesheet);
        
        let html_box = Self::find_html_layout(&mut layout_root);
        if let Some(html) = html_box {
            html.content_rect = Rect::new(0.0, 0.0, self.viewport_width, self.viewport_height);
            
            let body_box = Self::find_body_layout_in(html);
            if let Some(body) = body_box {
                let body_containing_block = Rect::new(
                    0.0,
                    0.0,
                    self.viewport_width - scrollbar_width,
                    self.viewport_height,
                );
                self.layout_body(body, &body_containing_block);
            }
            
            self.layout_positioned_elements(&mut layout_root, &containing_block);
            
            if let Some(body) = Self::find_body_layout(&mut layout_root) {
                return body.clone();
            }
        }

        
        let body_box = Self::find_body_layout(&mut layout_root);
        if let Some(body) = body_box {
            self.layout_body(body, &containing_block);
        }
        
        self.layout_positioned_elements(&mut layout_root, &containing_block);
        
        if let Some(body) = Self::find_body_layout(&mut layout_root) {
            return body.clone();
        }
        
        layout_root
    }
    
    fn layout_positioned_elements(&self, root: &mut LayoutBox, viewport: &Rect) {
        let mut positioned_elements: Vec<Vec<usize>> = Vec::new();
        self.collect_positioned_elements(root, &mut positioned_elements, Vec::new());
        
        for path in positioned_elements {
            let containing_block = self.find_positioned_containing_block(root, &path);
            self.layout_positioned_child(root, &path, &containing_block, viewport);
        }
    }
    
    fn collect_positioned_elements<'a>(
        &self,
        layout_box: &mut LayoutBox,
        result: &mut Vec<Vec<usize>>,
        current_path: Vec<usize>,
    ) {
        for (i, child) in layout_box.children.iter_mut().enumerate() {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_position = self.get_position_type(&child.style);
            if child_position == PositionType::Absolute || child_position == PositionType::Fixed {
                let mut path = current_path.clone();
                path.push(i);
                result.push(path);
            }
            
            let mut child_path = current_path.clone();
            child_path.push(i);
            self.collect_positioned_elements(child, result, child_path);
        }
    }
    
    fn find_positioned_containing_block(&self, root: &LayoutBox, path: &[usize]) -> Rect {
        let mut current = root;
        let mut containing_block = root.content_rect;
        
        for &idx in path {
            let current_position = self.get_position_type(&current.style);
            if current_position == PositionType::Relative 
                || current_position == PositionType::Absolute 
                || current_position == PositionType::Fixed {
                containing_block = current.content_rect;
            }
            
            if idx < current.children.len() {
                current = &current.children[idx];
            }
        }
        
        containing_block
    }
    
    fn layout_positioned_child(
        &self,
        root: &mut LayoutBox,
        path: &[usize],
        containing_block: &Rect,
        viewport: &Rect,
    ) {
        if path.is_empty() {
            return;
        }
        
        let mut current = root;
        for &idx in &path[..path.len() - 1] {
            if idx < current.children.len() {
                current = &mut current.children[idx];
            } else {
                return;
            }
        }
        
        let last_idx = path[path.len() - 1];
        if last_idx >= current.children.len() {
            return;
        }
        
        let child = &mut current.children[last_idx];
        let position_type = self.get_position_type(&child.style);
        
        let actual_containing_block = if position_type == PositionType::Fixed {
            *viewport
        } else {
            *containing_block
        };
        
        self.layout_absolute(child, &actual_containing_block);
    }
    
    fn find_html_layout(layout_box: &mut LayoutBox) -> Option<&mut LayoutBox> {
        match &layout_box.box_type {
            BoxType::BlockNode(elem) | BoxType::InlineNode(elem) => {
                if elem.tag_name.eq_ignore_ascii_case("html") {
                    return Some(layout_box);
                }
            }
            _ => {}
        }
        
        for child in &mut layout_box.children {
            if let Some(found) = Self::find_html_layout(child) {
                return Some(found);
            }
        }
        
        None
    }
    
    fn find_body_layout_in(layout_box: &mut LayoutBox) -> Option<&mut LayoutBox> {
        match &layout_box.box_type {
            BoxType::BlockNode(elem) | BoxType::InlineNode(elem) => {
                if elem.tag_name.eq_ignore_ascii_case("body") {
                    return Some(layout_box);
                }
            }
            _ => {}
        }
        
        for child in &mut layout_box.children {
            if let Some(found) = Self::find_body_layout_in(child) {
                return Some(found);
            }
        }
        
        None
    }
    
    fn find_body_layout(layout_box: &mut LayoutBox) -> Option<&mut LayoutBox> {
        match &layout_box.box_type {
            BoxType::BlockNode(elem) | BoxType::InlineNode(elem) => {
                if elem.tag_name.eq_ignore_ascii_case("body") {
                    return Some(layout_box);
                }
            }
            _ => {}
        }
        
        for child in &mut layout_box.children {
            if let Some(found) = Self::find_body_layout(child) {
                return Some(found);
            }
        }
        
        None
    }
    
    fn layout_body(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let width = if layout_box.dimensions.width > 0.0 {
            if layout_box.dimensions.width < 0.0 {
                let percent = -layout_box.dimensions.width;
                percent / 100.0 * containing_block.width
            } else {
                layout_box.dimensions.width
            }
        } else {
            containing_block.width
        };
        
        let body_height = if layout_box.dimensions.height != 0.0 {
            if layout_box.dimensions.height < 0.0 {
                let percent = -layout_box.dimensions.height;
                percent / 100.0 * containing_block.height
            } else {
                layout_box.dimensions.height
            }
        } else {
            containing_block.height
        };
        
        layout_box.content_rect.x = containing_block.x;
        layout_box.content_rect.y = containing_block.y;
        layout_box.content_rect.width = width;
        
        let resolved_padding = self.resolve_edge_percentages(layout_box.dimensions.padding, width);
        
        let content_x = containing_block.x + resolved_padding.left;
        let content_width = width - resolved_padding.horizontal();
        
        let mut y = containing_block.y + resolved_padding.top;
        let _total_height = 0.0_f32;
        let mut left_float_x = content_x;
        let mut left_float_max_y = y;
        let mut right_float_x = content_x + content_width;
        let mut right_float_max_y = y;
        let mut prev_margin_bottom = 0.0_f32;

        for child in &mut layout_box.children {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_position = self.get_position_type(&child.style);
            if child_position == PositionType::Absolute || child_position == PositionType::Fixed {
                continue;
            }
            
            let child_float = self.get_float(&child.style);
            let child_clear = self.get_clear(&child.style);
            
            let child_resolved_margin = self.resolve_edge_percentages(child.dimensions.margin, width);
            
            match child_clear {
                ClearType::Left | ClearType::Both => {
                    if left_float_max_y > y {
                        y = left_float_max_y;
                    }
                }
                ClearType::Right => {
                    if right_float_max_y > y {
                        y = right_float_max_y;
                    }
                }
                ClearType::None => {}
            }
            
            match child_clear {
                ClearType::Right | ClearType::Both => {
                    if right_float_max_y > y {
                        y = right_float_max_y;
                    }
                }
                ClearType::Left => {}
                ClearType::None => {}
            }
            
            let child_overflow = self.get_overflow(&child.style);
            let creates_bfc = child_overflow != Overflow::Visible;
            
            let mut adjusted_x = content_x;
            let mut adjusted_width = content_width;
            
            if child_float == FloatType::None && creates_bfc {
                if left_float_max_y > y {
                    adjusted_x = left_float_x;
                    adjusted_width = content_x + content_width - left_float_x;
                }
                if right_float_max_y > y {
                    adjusted_width = right_float_x - adjusted_x;
                }
            }
            
            let child_margin_top = child_resolved_margin.top;
            let child_margin_bottom = child_resolved_margin.bottom;
            let collapsed_margin = if child_float == FloatType::None {
                child_margin_top.max(prev_margin_bottom)
            } else {
                child_margin_top
            };
            let margin_adjustment = if child_float == FloatType::None {
                collapsed_margin - prev_margin_bottom
            } else {
                0.0
            };
            let child_y = y + margin_adjustment;
            
            let child_containing_block = Rect::new(
                adjusted_x,
                child_y,
                adjusted_width,
                body_height,
            );

            self.layout_box(child, &child_containing_block);
            
            match child_float {
                FloatType::Left => {
                    child.content_rect.x = left_float_x + child_resolved_margin.left;
                    child.content_rect.y = child_y;
                    left_float_x = child.content_rect.x + child.content_rect.width + child_resolved_margin.right;
                    left_float_max_y = child.content_rect.y + child.content_rect.height + child_resolved_margin.bottom;
                }
                FloatType::Right => {
                    let right_x = content_x + content_width - child.content_rect.width - child_resolved_margin.right;
                    child.content_rect.x = right_x;
                    child.content_rect.y = child_y;
                    right_float_x = child.content_rect.x - child_resolved_margin.left;
                    right_float_max_y = child.content_rect.y + child.content_rect.height + child_resolved_margin.bottom;
                }
                FloatType::None => {
                    let mut child_x = content_x + child_resolved_margin.left;
                    let mut child_width = child.content_rect.width;
                    
                    if creates_bfc {
                        if left_float_max_y > y {
                            child_x = left_float_x + child_resolved_margin.left;
                            child_width = content_x + content_width - left_float_x - child_resolved_margin.horizontal();
                        }
                        if right_float_max_y > y {
                            child_width = right_float_x - child_x - child_resolved_margin.right;
                        }
                    }
                    
                    let available_width = content_width - child.content_rect.width - child_resolved_margin.horizontal();
                    if child.dimensions.margin.left_auto && child.dimensions.margin.right_auto {
                        child_x = content_x + available_width / 2.0;
                    } else if child.dimensions.margin.left_auto {
                        child_x = content_x + available_width;
                    }
                    
                    child.content_rect.x = child_x;
                    child.content_rect.width = child_width;
                    child.content_rect.y = child_y;
                    
                    y = child.content_rect.y + child.content_rect.height + child_margin_bottom;
                    prev_margin_bottom = child_margin_bottom;
                }
            }
        }

        let float_height = left_float_max_y.max(right_float_max_y) - containing_block.y;
        let content_height = (y - (containing_block.y + resolved_padding.top)).max(0.0);
        
        eprintln!("y={}, containing_block.y={}, padding.top={}, prev_margin_bottom={}", 
                 y, containing_block.y, resolved_padding.top, prev_margin_bottom);
        eprintln!("content_height={}, float_height={}, padding.vertical()={}", 
                 content_height, float_height, resolved_padding.vertical());
        eprintln!("body_height={}, dimensions.height={}", body_height, layout_box.dimensions.height);
        
        let height = if layout_box.dimensions.height != 0.0 {
            body_height
        } else {
            content_height.max(float_height).max(0.0) + resolved_padding.vertical()
        };

        eprintln!("final height={}", height);
        eprintln!("=== layout_body END ===");

        layout_box.content_rect.height = height;
    }
    
    fn is_text_only(layout_box: &LayoutBox) -> bool {
        matches!(layout_box.box_type, BoxType::AnonymousBlock { .. }) 
            && layout_box.content_rect.width == 0.0 
            && layout_box.content_rect.height == 0.0
    }

    fn build_layout_tree(&self, node: &Node, stylesheet: &CssStylesheet) -> LayoutBox {
        match &node.node_type {
            NodeType::Document => {
                let mut layout_box = LayoutBox::new(
                    BoxType::AnonymousBlock { text: String::new() },
                    ComputedStyle::new(),
                );

                for child in &node.children {
                    let child_box = self.build_layout_tree(child, stylesheet);
                    layout_box.children.push(child_box);
                }

                layout_box
            }
            NodeType::Element(element) => {
                let mut style = ComputedStyle::new();

                Self::apply_default_styles(&element.tag_name, &mut style);

                for rule in stylesheet.find_matching_rules(element) {
                    style.merge(&rule.declarations);
                }

                if let Some(inline_style) = element.attributes.get("style") {
                    let inline_declarations = Self::parse_inline_style(inline_style);
                    style.merge(&inline_declarations.properties);
                }

                let display = self.get_display_type(&style);

                let box_type = match display {
                    DisplayType::Block | DisplayType::Flex | DisplayType::Grid => BoxType::BlockNode(element.clone()),
                    DisplayType::Inline | DisplayType::InlineBlock => BoxType::InlineNode(element.clone()),
                    DisplayType::Table | DisplayType::TableRow | DisplayType::TableCell 
                    | DisplayType::TableRowGroup | DisplayType::TableHeaderGroup 
                    | DisplayType::TableFooterGroup | DisplayType::TableCaption
                    | DisplayType::TableColumnGroup | DisplayType::TableColumn => {
                        BoxType::BlockNode(element.clone())
                    }
                    DisplayType::None => {
                        return LayoutBox::new(BoxType::BlockNode(element.clone()), style);
                    }
                };

                let mut layout_box = LayoutBox::new(box_type, style);
                layout_box.dimensions = self.parse_dimensions(&layout_box.style);

                for child in &node.children {
                    let child_box = self.build_layout_tree(child, stylesheet);
                    layout_box.children.push(child_box);
                }

                layout_box
            }
            NodeType::Text(text) => {
                let style = ComputedStyle::new();
                let mut layout_box = LayoutBox::new(BoxType::AnonymousBlock { text: text.clone() }, style);

                if !text.trim().is_empty() {
                    let font_size = 16.0;
                    let metrics = measure_text(text, font_size);
                    layout_box.content_rect = Rect::new(0.0, 0.0, metrics.width, metrics.height);
                }

                layout_box
            }
            _ => {
                let mut layout_box = LayoutBox::new(
                    BoxType::AnonymousBlock { text: String::new() },
                    ComputedStyle::new(),
                );

                for child in &node.children {
                    let child_box = self.build_layout_tree(child, stylesheet);
                    layout_box.children.push(child_box);
                }

                layout_box
            }
        }
    }

    fn parse_inline_style(inline_style: &str) -> ComputedStyle {
        let mut style = ComputedStyle::new();
        
        for part in inline_style.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            
            if let Some(colon_pos) = part.find(':') {
                let property = part[..colon_pos].trim().to_string();
                let value = part[colon_pos + 1..].trim().to_string();
                style.insert(property, value);
            }
        }
        
        style
    }

    fn apply_default_styles(tag_name: &str, style: &mut ComputedStyle) {
        let tag_lower = tag_name.to_lowercase();
        
        match tag_lower.as_str() {
            "head" | "style" | "script" | "meta" | "link" | "title" | "base" | "noscript" => {
                style.insert("display".to_string(), "none".to_string());
            }
            "span" | "a" | "em" | "strong" | "b" | "i" | "u" | "small" | "big" | "sub" | "sup" => {
                style.insert("display".to_string(), "inline".to_string());
            }
            "div" | "p" | "li" | "form" | "header" | "footer" | "section" | "article" | "nav" | "aside" | "main" => {
                style.insert("display".to_string(), "block".to_string());
            },
            "h1" => {
                style.insert("display".to_string(), "block".to_string());
                style.insert("font-size".to_string(), "2em".to_string());
            },
            "h2" => {
                style.insert("display".to_string(), "block".to_string());
                style.insert("font-size".to_string(), "1.5em".to_string());
            },
            "h3" => {
                style.insert("display".to_string(), "block".to_string());
                style.insert("font-size".to_string(), "1.25em".to_string());
            },
            "ul" | "ol" => {
                style.insert("display".to_string(), "block".to_string());
                style.properties.entry("margin-top".to_string()).or_insert_with(|| "16px".to_string());
                style.properties.entry("margin-bottom".to_string()).or_insert_with(|| "16px".to_string());
                style.properties.entry("padding-left".to_string()).or_insert_with(|| "40px".to_string());
            },
            "pre" => {
                style.insert("display".to_string(), "block".to_string());
                style.properties.entry("white-space".to_string()).or_insert_with(|| "pre".to_string());
                style.properties.entry("font-family".to_string()).or_insert_with(|| "monospace".to_string());
                style.properties.entry("margin".to_string()).or_insert_with(|| "1em 0".to_string());
            },
            "table" => {
                style.insert("display".to_string(), "table".to_string());
            },
            "tr" => {
                style.insert("display".to_string(), "table-row".to_string());
            },
            "td" | "th" => {
                style.insert("display".to_string(), "table-cell".to_string());
            },
            "thead" => {
                style.insert("display".to_string(), "table-header-group".to_string());
            },
            "tbody" => {
                style.insert("display".to_string(), "table-row-group".to_string());
            },
            "tfoot" => {
                style.insert("display".to_string(), "table-footer-group".to_string());
            },
            "caption" => {
                style.insert("display".to_string(), "table-caption".to_string());
            },
            _ => {}
        }
    }

    fn get_display_type(&self, style: &ComputedStyle) -> DisplayType {
        match style.get("display") {
            Some(value) => match value.as_str() {
                "block" => DisplayType::Block,
                "inline" => DisplayType::Inline,
                "inline-block" => DisplayType::InlineBlock,
                "flex" => DisplayType::Flex,
                "grid" => DisplayType::Grid,
                "none" => DisplayType::None,
                "table" => DisplayType::Table,
                "table-row" => DisplayType::TableRow,
                "table-cell" => DisplayType::TableCell,
                "table-caption" => DisplayType::TableCaption,
                "table-row-group" => DisplayType::TableRowGroup,
                "table-header-group" => DisplayType::TableHeaderGroup,
                "table-footer-group" => DisplayType::TableFooterGroup,
                "table-column-group" => DisplayType::TableColumnGroup,
                "table-column" => DisplayType::TableColumn,
                _ => DisplayType::Block,
            },
            None => DisplayType::Block,
        }
    }

    fn parse_dimensions(&self, style: &ComputedStyle) -> Dimensions {
        let mut dimensions = Dimensions::default();
        dimensions.tab_size = 8.0;

        if let Some(width) = style.get("width") {
            dimensions.width = self.parse_length(width);
        }

        if let Some(height) = style.get("height") {
            dimensions.height = self.parse_length(height);
        }

        if let Some(min_width) = style.get("min-width") {
            let value = self.parse_length(min_width);
            if value > 0.0 {
                dimensions.min_width = Some(value);
            }
        }

        if let Some(max_width) = style.get("max-width") {
            let value = self.parse_length(max_width);
            if value > 0.0 {
                dimensions.max_width = Some(value);
            }
        }

        if let Some(min_height) = style.get("min-height") {
            let value = self.parse_length(min_height);
            if value > 0.0 {
                dimensions.min_height = Some(value);
            }
        }

        if let Some(max_height) = style.get("max-height") {
            let value = self.parse_length(max_height);
            if value > 0.0 {
                dimensions.max_height = Some(value);
            }
        }

        dimensions.margin = self.parse_edge_values(style, "margin");
        dimensions.padding = self.parse_edge_values(style, "padding");
        dimensions.border = self.parse_border(style);
        dimensions.position = self.parse_position(style);

        if let Some(z_index) = style.get("z-index") {
            if z_index.trim() != "auto" {
                if let Ok(value) = z_index.trim().parse::<i32>() {
                    dimensions.z_index = Some(value);
                }
            }
        }

        if let Some(aspect_ratio) = style.get("aspect-ratio") {
            let aspect_ratio = aspect_ratio.trim();
            if aspect_ratio.contains('/') {
                let parts: Vec<&str> = aspect_ratio.split('/').collect();
                if parts.len() == 2 {
                    if let (Ok(w), Ok(h)) = (parts[0].trim().parse::<f32>(), parts[1].trim().parse::<f32>()) {
                        if h > 0.0 {
                            dimensions.aspect_ratio = Some(w / h);
                        }
                    }
                }
            } else if let Ok(value) = aspect_ratio.parse::<f32>() {
                if value > 0.0 {
                    dimensions.aspect_ratio = Some(value);
                }
            }
        }

        if let Some(visibility) = style.get("visibility") {
            match visibility.trim() {
                "visible" => dimensions.visibility = Visibility::Visible,
                "hidden" => dimensions.visibility = Visibility::Hidden,
                "collapse" => dimensions.visibility = Visibility::Collapse,
                _ => {}
            }
        }

        if let Some(forced_color_adjust) = style.get("forced-color-adjust") {
            match forced_color_adjust.trim() {
                "auto" => dimensions.forced_color_adjust = ForcedColorAdjust::Auto,
                "none" => dimensions.forced_color_adjust = ForcedColorAdjust::None,
                _ => {}
            }
        }

        if let Some(color_scheme) = style.get("color-scheme") {
            match color_scheme.trim() {
                "normal" => dimensions.color_scheme = ColorScheme::Normal,
                "light" => dimensions.color_scheme = ColorScheme::Light,
                "dark" => dimensions.color_scheme = ColorScheme::Dark,
                "light dark" | "dark light" => dimensions.color_scheme = ColorScheme::Normal,
                "only light" => dimensions.color_scheme = ColorScheme::OnlyLight,
                "only dark" => dimensions.color_scheme = ColorScheme::OnlyDark,
                _ => {}
            }
        }

        if let Some(speak) = style.get("speak") {
            match speak.trim() {
                "normal" => dimensions.speak = Speak::Normal,
                "none" => dimensions.speak = Speak::None,
                "spell-out" => dimensions.speak = Speak::SpellOut,
                _ => {}
            }
        }

        if let Some(speak_as) = style.get("speak-as") {
            match speak_as.trim() {
                "normal" => dimensions.speak_as = SpeakAs::Normal,
                "no-spell-out" => dimensions.speak_as = SpeakAs::NoSpellOut,
                "digits" => dimensions.speak_as = SpeakAs::Digits,
                "literal-punctuation" => dimensions.speak_as = SpeakAs::LiteralPunctuation,
                "no-punctuation" => dimensions.speak_as = SpeakAs::NoPunctuation,
                _ => {}
            }
        }

        if let Some(nav_up) = style.get("nav-up").or_else(|| style.get("nav-down")).or_else(|| style.get("nav-left")).or_else(|| style.get("nav-right")) {
            match nav_up.trim() {
                "auto" => dimensions.nav_up = NavUp::Auto,
                "left" => dimensions.nav_up = NavUp::Left,
                "right" => dimensions.nav_up = NavUp::Right,
                "up" => dimensions.nav_up = NavUp::Up,
                "down" => dimensions.nav_up = NavUp::Down,
                _ => {}
            }
        }

        if let Some(inert) = style.get("inert") {
            match inert.trim() {
                "" | "true" | "inert" => dimensions.inert = Inert::True,
                "false" | "auto" => dimensions.inert = Inert::False,
                _ => dimensions.inert = Inert::False
            }
        }

        if let Some(role) = style.get("role") {
            dimensions.accessibility_features.role = Some(role.trim().to_string());
        }

        if let Some(aria_label) = style.get("aria-label") {
            dimensions.accessibility_features.aria_label = Some(aria_label.trim().to_string());
        }

        if let Some(aria_describedby) = style.get("aria-describedby") {
            dimensions.accessibility_features.aria_describedby = Some(aria_describedby.trim().to_string());
        }

        if let Some(aria_hidden) = style.get("aria-hidden") {
            match aria_hidden.trim() {
                "true" => dimensions.accessibility_features.aria_hidden = true,
                "false" => dimensions.accessibility_features.aria_hidden = false,
                _ => {}
            }
        }

        if let Some(tabindex) = style.get("tabindex") {
            if let Ok(idx) = tabindex.trim().parse::<i32>() {
                dimensions.accessibility_features.tabindex = Some(idx);
            }
        }

        if let Some(content) = style.get("content") {
            let content_str = content.trim();
            if content_str != "none" && !content_str.is_empty() {
                dimensions.pseudo_before = Some(PseudoElementData {
                    element_type: PseudoElement::Before,
                    content: Self::parse_content_value(content_str),
                    style: ComputedStyle::new(),
                });
            }
        }

        if let Some(after_content) = style.get("::after-content").or_else(|| style.get("after-content")) {
            let content_str = after_content.trim();
            if content_str != "none" && !content_str.is_empty() {
                dimensions.pseudo_after = Some(PseudoElementData {
                    element_type: PseudoElement::After,
                    content: Self::parse_content_value(content_str),
                    style: ComputedStyle::new(),
                });
            }
        }

        if let Some(opacity) = style.get("opacity") {
            if let Ok(value) = opacity.trim().parse::<f32>() {
                dimensions.opacity = value.clamp(0.0, 1.0);
            }
        }

        if let Some(text_align) = style.get("text-align") {
            match text_align.trim() {
                "left" => dimensions.text_align = TextAlign::Left,
                "center" => dimensions.text_align = TextAlign::Center,
                "right" => dimensions.text_align = TextAlign::Right,
                "justify" => dimensions.text_align = TextAlign::Justify,
                "start" => dimensions.text_align = TextAlign::Start,
                "end" => dimensions.text_align = TextAlign::End,
                _ => {}
            }
        }

        if let Some(white_space) = style.get("white-space") {
            match white_space.trim() {
                "normal" => dimensions.white_space = WhiteSpace::Normal,
                "pre" => dimensions.white_space = WhiteSpace::Pre,
                "nowrap" => dimensions.white_space = WhiteSpace::Nowrap,
                "pre-wrap" => dimensions.white_space = WhiteSpace::PreWrap,
                "pre-line" => dimensions.white_space = WhiteSpace::PreLine,
                "break-spaces" => dimensions.white_space = WhiteSpace::BreakSpaces,
                _ => {}
            }
        }

        if let Some(word_wrap) = style.get("word-wrap") {
            match word_wrap.trim() {
                "normal" => dimensions.word_wrap = WordWrap::Normal,
                "break-word" => dimensions.word_wrap = WordWrap::BreakWord,
                "anywhere" => dimensions.word_wrap = WordWrap::Anywhere,
                _ => {}
            }
        }

        if let Some(text_overflow) = style.get("text-overflow") {
            match text_overflow.trim() {
                "clip" => dimensions.text_overflow = TextOverflow::Clip,
                "ellipsis" => dimensions.text_overflow = TextOverflow::Ellipsis,
                _ => {}
            }
        }

        if let Some(columns) = style.get("columns") {
            let parts: Vec<&str> = columns.trim().split_whitespace().collect();
            for part in &parts {
                if let Ok(count) = part.parse::<usize>() {
                    dimensions.column_count = Some(count);
                } else if part.ends_with("px") || part.ends_with("em") || part.ends_with("rem") || *part == "auto" {
                    dimensions.column_width = Some(self.parse_length(part));
                }
            }
        }

        if let Some(column_count) = style.get("column-count") {
            if let Ok(count) = column_count.trim().parse::<usize>() {
                dimensions.column_count = Some(count);
            }
        }

        if let Some(column_width) = style.get("column-width") {
            dimensions.column_width = Some(self.parse_length(column_width));
        }

        if let Some(column_gap) = style.get("column-gap") {
            dimensions.column_gap = self.parse_length(column_gap);
        }

        if let Some(column_rule_width) = style.get("column-rule-width") {
            dimensions.column_rule_width = self.parse_length(column_rule_width);
        }

        if let Some(column_fill) = style.get("column-fill") {
            match column_fill.trim() {
                "balance" => dimensions.column_fill = ColumnFill::Balance,
                "auto" => dimensions.column_fill = ColumnFill::Auto,
                _ => {}
            }
        }

        if let Some(column_span) = style.get("column-span") {
            match column_span.trim() {
                "none" => dimensions.column_span = ColumnSpan::None,
                "all" => dimensions.column_span = ColumnSpan::All,
                _ => {}
            }
        }

        if let Some(column_rule) = style.get("column-rule") {
            let parts: Vec<&str> = column_rule.trim().split_whitespace().collect();
            for part in &parts {
                match *part {
                    "none" | "hidden" => dimensions.column_rule_width = 0.0,
                    "solid" | "dashed" | "dotted" | "double" | "groove" | "ridge" | "inset" | "outset" => {}
                    _ if part.ends_with("px") || part.ends_with("em") => {
                        dimensions.column_rule_width = self.parse_length(part);
                    }
                    _ => {}
                }
            }
        }

        if let Some(break_before) = style.get("break-before") {
            match break_before.trim() {
                "auto" => dimensions.break_before = BreakBehavior::Auto,
                "avoid" => dimensions.break_before = BreakBehavior::Avoid,
                "avoid-column" => dimensions.break_before = BreakBehavior::AvoidColumn,
                "avoid-page" => dimensions.break_before = BreakBehavior::AvoidPage,
                _ => {}
            }
        }

        if let Some(break_after) = style.get("break-after") {
            match break_after.trim() {
                "auto" => dimensions.break_after = BreakBehavior::Auto,
                "avoid" => dimensions.break_after = BreakBehavior::Avoid,
                "avoid-column" => dimensions.break_after = BreakBehavior::AvoidColumn,
                "avoid-page" => dimensions.break_after = BreakBehavior::AvoidPage,
                _ => {}
            }
        }

        if let Some(break_inside) = style.get("break-inside") {
            match break_inside.trim() {
                "auto" => dimensions.break_inside = BreakBehavior::Auto,
                "avoid" => dimensions.break_inside = BreakBehavior::Avoid,
                "avoid-column" => dimensions.break_inside = BreakBehavior::AvoidColumn,
                "avoid-page" => dimensions.break_inside = BreakBehavior::AvoidPage,
                _ => {}
            }
        }

        if let Some(box_decoration_break) = style.get("box-decoration-break") {
            match box_decoration_break.trim() {
                "slice" => dimensions.box_decoration_break = BoxDecorationBreak::Slice,
                "clone" => dimensions.box_decoration_break = BoxDecorationBreak::Clone,
                _ => {}
            }
        }

        if let Some(contain_intrinsic_size) = style.get("contain-intrinsic-size") {
            let parts: Vec<&str> = contain_intrinsic_size.trim().split_whitespace().collect();
            if parts.len() >= 1 {
                if parts[0] != "none" && parts[0] != "auto" {
                    let size = self.parse_length_with_font_size(parts[0], 16.0);
                    dimensions.contain_intrinsic_size.width = Some(size);
                    if parts.len() >= 2 {
                        let height = self.parse_length_with_font_size(parts[1], 16.0);
                        dimensions.contain_intrinsic_size.height = Some(height);
                    }
                }
            }
        }

        if let Some(content_visibility) = style.get("content-visibility") {
            match content_visibility.trim() {
                "visible" => dimensions.content_visibility = ContentVisibility::Visible,
                "hidden" => dimensions.content_visibility = ContentVisibility::Hidden,
                "auto" => dimensions.content_visibility = ContentVisibility::Auto,
                _ => {}
            }
        }

        if let Some(inset) = style.get("inset") {
            let parts: Vec<&str> = inset.trim().split_whitespace().collect();
            match parts.len() {
                1 => {
                    let value = self.parse_length(parts[0]);
                    dimensions.position.top = Some(value);
                    dimensions.position.right = Some(value);
                    dimensions.position.bottom = Some(value);
                    dimensions.position.left = Some(value);
                }
                2 => {
                    let vertical = self.parse_length(parts[0]);
                    let horizontal = self.parse_length(parts[1]);
                    dimensions.position.top = Some(vertical);
                    dimensions.position.bottom = Some(vertical);
                    dimensions.position.left = Some(horizontal);
                    dimensions.position.right = Some(horizontal);
                }
                3 => {
                    let top = self.parse_length(parts[0]);
                    let horizontal = self.parse_length(parts[1]);
                    let bottom = self.parse_length(parts[2]);
                    dimensions.position.top = Some(top);
                    dimensions.position.right = Some(horizontal);
                    dimensions.position.bottom = Some(bottom);
                    dimensions.position.left = Some(horizontal);
                }
                4 => {
                    dimensions.position.top = Some(self.parse_length(parts[0]));
                    dimensions.position.right = Some(self.parse_length(parts[1]));
                    dimensions.position.bottom = Some(self.parse_length(parts[2]));
                    dimensions.position.left = Some(self.parse_length(parts[3]));
                }
                _ => {}
            }
        }

        if let Some(columns) = style.get("columns") {
            let parts: Vec<&str> = columns.split_whitespace().collect();
            for part in parts {
                if let Ok(count) = part.parse::<usize>() {
                    dimensions.column_count = Some(count);
                } else if let Ok(width) = part.parse::<f32>() {
                    dimensions.column_width = Some(width);
                }
            }
        }

        if let Some(transform) = style.get("transform") {
            dimensions.transform = self.parse_transform(transform);
        }

        if let Some(direction) = style.get("direction") {
            match direction.trim() {
                "ltr" => dimensions.direction = Direction::Ltr,
                "rtl" => dimensions.direction = Direction::Rtl,
                _ => {}
            }
        }

        if let Some(writing_mode) = style.get("writing-mode") {
            match writing_mode.trim() {
                "horizontal-tb" => dimensions.writing_mode = WritingMode::HorizontalTb,
                "vertical-lr" => dimensions.writing_mode = WritingMode::VerticalLr,
                "vertical-rl" => dimensions.writing_mode = WritingMode::VerticalRl,
                _ => {}
            }
        }

        if let Some(object_fit) = style.get("object-fit") {
            match object_fit.trim() {
                "fill" => dimensions.object_fit = ObjectFit::Fill,
                "contain" => dimensions.object_fit = ObjectFit::Contain,
                "cover" => dimensions.object_fit = ObjectFit::Cover,
                "none" => dimensions.object_fit = ObjectFit::None,
                "scale-down" => dimensions.object_fit = ObjectFit::ScaleDown,
                _ => {}
            }
        }

        if let Some(border_collapse) = style.get("border-collapse") {
            match border_collapse.trim() {
                "separate" => dimensions.border_collapse = BorderCollapse::Separate,
                "collapse" => dimensions.border_collapse = BorderCollapse::Collapse,
                _ => {}
            }
        }

        if let Some(border_spacing) = style.get("border-spacing") {
            dimensions.border_spacing = self.parse_length(border_spacing);
        }

        if let Some(caption_side) = style.get("caption-side") {
            match caption_side.trim() {
                "top" => dimensions.caption_side = CaptionSide::Top,
                "bottom" => dimensions.caption_side = CaptionSide::Bottom,
                _ => {}
            }
        }

        if let Some(table_layout) = style.get("table-layout") {
            match table_layout.trim() {
                "auto" => dimensions.table_layout = TableLayout::Auto,
                "fixed" => dimensions.table_layout = TableLayout::Fixed,
                _ => {}
            }
        }

        if let Some(empty_cells) = style.get("empty-cells") {
            match empty_cells.trim() {
                "show" => dimensions.empty_cells = EmptyCells::Show,
                "hide" => dimensions.empty_cells = EmptyCells::Hide,
                _ => {}
            }
        }

        if let Some(contain) = style.get("contain") {
            match contain.trim() {
                "none" => dimensions.contain = Contain::None,
                "layout" => dimensions.contain = Contain::Layout,
                "paint" => dimensions.contain = Contain::Paint,
                "size" => dimensions.contain = Contain::Size,
                "content" => dimensions.contain = Contain::Content,
                "strict" => dimensions.contain = Contain::Strict,
                _ => {}
            }
        }

        if let Some(resize) = style.get("resize") {
            match resize.trim() {
                "none" => dimensions.resize = Resize::None,
                "both" => dimensions.resize = Resize::Both,
                "horizontal" => dimensions.resize = Resize::Horizontal,
                "vertical" => dimensions.resize = Resize::Vertical,
                _ => {}
            }
        }

        if let Some(line_height) = style.get("line-height") {
            let font_size = self.get_font_size(style);
            let value = line_height.trim();
            if value.ends_with("px") {
                dimensions.line_height = Some(self.parse_length(value));
            } else if value == "normal" {
                dimensions.line_height = Some(font_size * 1.5);
            } else if let Ok(ratio) = value.parse::<f32>() {
                dimensions.line_height = Some(font_size * ratio);
            }
        }

        if let Some(writing_mode) = style.get("writing-mode") {
            match writing_mode.trim() {
                "horizontal-tb" => dimensions.writing_mode = WritingMode::HorizontalTb,
                "vertical-lr" => dimensions.writing_mode = WritingMode::VerticalLr,
                "vertical-rl" => dimensions.writing_mode = WritingMode::VerticalRl,
                _ => {}
            }
        }

        if let Some(direction) = style.get("direction") {
            match direction.trim() {
                "ltr" => dimensions.direction = Direction::Ltr,
                "rtl" => dimensions.direction = Direction::Rtl,
                _ => {}
            }
        }

        if let Some(word_break) = style.get("word-break") {
            match word_break.trim() {
                "normal" => dimensions.word_break = WordBreakMode::Normal,
                "break-all" => dimensions.word_break = WordBreakMode::BreakAll,
                "break-word" => dimensions.word_break = WordBreakMode::BreakWord,
                "keep-all" => dimensions.word_break = WordBreakMode::KeepAll,
                _ => {}
            }
        }

        if let Some(hyphens) = style.get("hyphens") {
            match hyphens.trim() {
                "none" => dimensions.hyphens = HyphensMode::None,
                "manual" => dimensions.hyphens = HyphensMode::Manual,
                "auto" => dimensions.hyphens = HyphensMode::Auto,
                _ => {}
            }
        }

        if let Some(direction) = style.get("direction") {
            match direction.trim() {
                "ltr" => dimensions.direction = Direction::Ltr,
                "rtl" => dimensions.direction = Direction::Rtl,
                _ => {}
            }
        }

        if let Some(text_indent) = style.get("text-indent") {
            let parts: Vec<&str> = text_indent.trim().split_whitespace().collect();
            if !parts.is_empty() {
                if let Ok(value) = parts[0].parse::<f32>() {
                    dimensions.text_indent = value;
                    if parts.len() > 1 {
                        match parts[1] {
                            "each-line" => dimensions.text_indent_mode = TextIndentMode::EachLine,
                            "hanging" => dimensions.text_indent_mode = TextIndentMode::Hanging,
                            _ => {}
                        }
                    }
                }
            }
        }

        if let Some(text_align_last) = style.get("text-align-last") {
            match text_align_last.trim() {
                "auto" => dimensions.text_align_last = TextAlignLast::Auto,
                "left" => dimensions.text_align_last = TextAlignLast::Left,
                "right" => dimensions.text_align_last = TextAlignLast::Right,
                "center" => dimensions.text_align_last = TextAlignLast::Center,
                "justify" => dimensions.text_align_last = TextAlignLast::Justify,
                _ => {}
            }
        }

        if let Some(text_justify) = style.get("text-justify") {
            match text_justify.trim() {
                "none" => dimensions.text_justify = TextJustify::None,
                "auto" => dimensions.text_justify = TextJustify::Auto,
                "inter-word" => dimensions.text_justify = TextJustify::InterWord,
                "inter-character" => dimensions.text_justify = TextJustify::InterCharacter,
                _ => {}
            }
        }

        if let Some(unicode_bidi) = style.get("unicode-bidi") {
            match unicode_bidi.trim() {
                "normal" => dimensions.unicode_bidi = UnicodeBidi::Normal,
                "embed" => dimensions.unicode_bidi = UnicodeBidi::Embed,
                "isolate" => dimensions.unicode_bidi = UnicodeBidi::Isolate,
                "bidi-override" => dimensions.unicode_bidi = UnicodeBidi::BidiOverride,
                "isolate-override" => dimensions.unicode_bidi = UnicodeBidi::IsolateOverride,
                "plaintext" => dimensions.unicode_bidi = UnicodeBidi::Plaintext,
                _ => {}
            }
        }

        if let Some(font_variant_caps) = style.get("font-variant-caps").or_else(|| style.get("font-variant")) {
            match font_variant_caps.trim() {
                "normal" => dimensions.font_variant_caps = FontVariantCaps::Normal,
                "small-caps" => dimensions.font_variant_caps = FontVariantCaps::SmallCaps,
                "all-small-caps" => dimensions.font_variant_caps = FontVariantCaps::AllSmallCaps,
                "petite-caps" => dimensions.font_variant_caps = FontVariantCaps::PetiteCaps,
                "all-petite-caps" => dimensions.font_variant_caps = FontVariantCaps::AllPetiteCaps,
                "unicase" => dimensions.font_variant_caps = FontVariantCaps::Unicase,
                "titling-caps" => dimensions.font_variant_caps = FontVariantCaps::TitlingCaps,
                _ => {}
            }
        }

        if let Some(font_kerning) = style.get("font-kerning") {
            match font_kerning.trim() {
                "auto" => dimensions.font_kerning = FontKerning::Auto,
                "normal" => dimensions.font_kerning = FontKerning::Normal,
                "none" => dimensions.font_kerning = FontKerning::None,
                _ => {}
            }
        }

        if let Some(writing_mode) = style.get("writing-mode") {
            match writing_mode.trim() {
                "horizontal-tb" => dimensions.writing_mode = WritingMode::HorizontalTb,
                "vertical-rl" => dimensions.writing_mode = WritingMode::VerticalRl,
                "vertical-lr" => dimensions.writing_mode = WritingMode::VerticalLr,
                "sideways-rl" => dimensions.writing_mode = WritingMode::SidewaysRl,
                "sideways-lr" => dimensions.writing_mode = WritingMode::SidewaysLr,
                _ => {}
            }
        }

        if let Some(text_orientation) = style.get("text-orientation") {
            match text_orientation.trim() {
                "mixed" => dimensions.text_orientation = TextOrientation::Mixed,
                "upright" => dimensions.text_orientation = TextOrientation::Upright,
                "sideways" => dimensions.text_orientation = TextOrientation::Sideways,
                _ => {}
            }
        }

        if let Some(hanging_punctuation) = style.get("hanging-punctuation") {
            match hanging_punctuation.trim() {
                "none" => dimensions.hanging_punctuation = HangingPunctuation::None,
                "first" => dimensions.hanging_punctuation = HangingPunctuation::First,
                "last" => dimensions.hanging_punctuation = HangingPunctuation::Last,
                "allow-end" => dimensions.hanging_punctuation = HangingPunctuation::AllowEnd,
                "force" => dimensions.hanging_punctuation = HangingPunctuation::Force,
                _ => {}
            }
        }

        if let Some(line_break) = style.get("line-break") {
            match line_break.trim() {
                "auto" => dimensions.line_break = LineBreak::Auto,
                "loose" => dimensions.line_break = LineBreak::Loose,
                "normal" => dimensions.line_break = LineBreak::Normal,
                "strict" => dimensions.line_break = LineBreak::Strict,
                "anywhere" => dimensions.line_break = LineBreak::Anywhere,
                _ => {}
            }
        }

        if let Some(text_combine) = style.get("text-combine-upright") {
            match text_combine.trim() {
                "none" => dimensions.text_combine_upright = TextCombineUpright::None,
                "all" => dimensions.text_combine_upright = TextCombineUpright::All,
                "digits" => dimensions.text_combine_upright = TextCombineUpright::Digits,
                _ => {}
            }
        }

        if let Some(transition_property) = style.get("transition-property") {
            match transition_property.trim() {
                "all" => dimensions.transition_property = TransitionProperty::All,
                "none" => dimensions.transition_property = TransitionProperty::None,
                _ => dimensions.transition_property = TransitionProperty::All
            }
        }

        if let Some(transition_duration) = style.get("transition-duration") {
            let duration_str = transition_duration.trim().trim_end_matches('s');
            if let Ok(duration) = duration_str.parse::<f32>() {
                dimensions.transition_duration = duration * 1000.0;
            }
        }

        if let Some(transition_delay) = style.get("transition-delay") {
            let delay_str = transition_delay.trim().trim_end_matches('s');
            if let Ok(delay) = delay_str.parse::<f32>() {
                dimensions.transition_delay = delay * 1000.0;
            }
        }

        if let Some(timing_function) = style.get("transition-timing-function").or_else(|| style.get("animation-timing-function")) {
            match timing_function.trim() {
                "linear" => {
                    dimensions.transition_timing_function = TimingFunction::Linear;
                    dimensions.animation_timing_function = TimingFunction::Linear;
                }
                "ease" => {
                    dimensions.transition_timing_function = TimingFunction::Ease;
                    dimensions.animation_timing_function = TimingFunction::Ease;
                }
                "ease-in" => {
                    dimensions.transition_timing_function = TimingFunction::EaseIn;
                    dimensions.animation_timing_function = TimingFunction::EaseIn;
                }
                "ease-out" => {
                    dimensions.transition_timing_function = TimingFunction::EaseOut;
                    dimensions.animation_timing_function = TimingFunction::EaseOut;
                }
                "ease-in-out" => {
                    dimensions.transition_timing_function = TimingFunction::EaseInOut;
                    dimensions.animation_timing_function = TimingFunction::EaseInOut;
                }
                "step-start" => {
                    dimensions.transition_timing_function = TimingFunction::StepStart;
                    dimensions.animation_timing_function = TimingFunction::StepStart;
                }
                "step-end" => {
                    dimensions.transition_timing_function = TimingFunction::StepEnd;
                    dimensions.animation_timing_function = TimingFunction::StepEnd;
                }
                _ => {}
            }
        }

        if let Some(animation_name) = style.get("animation-name") {
            dimensions.animation_name = animation_name.trim().to_string();
        }

        if let Some(animation_duration) = style.get("animation-duration") {
            let duration_str = animation_duration.trim().trim_end_matches('s');
            if let Ok(duration) = duration_str.parse::<f32>() {
                dimensions.animation_duration = duration * 1000.0;
            }
        }

        if let Some(animation_delay) = style.get("animation-delay") {
            let delay_str = animation_delay.trim().trim_end_matches('s');
            if let Ok(delay) = delay_str.parse::<f32>() {
                dimensions.animation_delay = delay * 1000.0;
            }
        }

        if let Some(iteration_count) = style.get("animation-iteration-count") {
            match iteration_count.trim() {
                "infinite" => dimensions.animation_iteration_count = f32::INFINITY,
                count => if let Ok(c) = count.parse::<f32>() {
                    dimensions.animation_iteration_count = c;
                }
            }
        }

        if let Some(direction) = style.get("animation-direction") {
            match direction.trim() {
                "normal" => dimensions.animation_direction = AnimationDirection::Normal,
                "reverse" => dimensions.animation_direction = AnimationDirection::Reverse,
                "alternate" => dimensions.animation_direction = AnimationDirection::Alternate,
                "alternate-reverse" => dimensions.animation_direction = AnimationDirection::AlternateReverse,
                _ => {}
            }
        }

        if let Some(fill_mode) = style.get("animation-fill-mode") {
            match fill_mode.trim() {
                "none" => dimensions.animation_fill_mode = AnimationFillMode::None,
                "forwards" => dimensions.animation_fill_mode = AnimationFillMode::Forwards,
                "backwards" => dimensions.animation_fill_mode = AnimationFillMode::Backwards,
                "both" => dimensions.animation_fill_mode = AnimationFillMode::Both,
                _ => {}
            }
        }

        if let Some(play_state) = style.get("animation-play-state") {
            match play_state.trim() {
                "running" => dimensions.animation_play_state = AnimationPlayState::Running,
                "paused" => dimensions.animation_play_state = AnimationPlayState::Paused,
                _ => {}
            }
        }

        if let Some(composition) = style.get("animation-composition") {
            match composition.trim() {
                "replace" => dimensions.animation_composition = AnimationComposition::Replace,
                "add" => dimensions.animation_composition = AnimationComposition::Add,
                "accumulate" => dimensions.animation_composition = AnimationComposition::Accumulate,
                _ => {}
            }
        }

        if let Some(behavior) = style.get("animation-behavior").or_else(|| style.get("transition-behavior")) {
            match behavior.trim() {
                "normal" => dimensions.animation_behavior = TransitionBehavior::Normal,
                "discrete" => dimensions.animation_behavior = TransitionBehavior::Discrete,
                "allow-discrete" => dimensions.animation_behavior = TransitionBehavior::AllowDiscrete,
                _ => {}
            }
        }

        if let Some(text_decoration) = style.get("text-decoration-line").or_else(|| style.get("text-decoration")) {
            let decorations: Vec<&str> = text_decoration.split_whitespace().collect();
            let mut has_underline = false;
            let mut has_overline = false;
            let mut has_line_through = false;

            for dec in &decorations {
                match *dec {
                    "underline" => has_underline = true,
                    "overline" => has_overline = true,
                    "line-through" => has_line_through = true,
                    "none" => {},
                    _ => {}
                }
            }

            dimensions.text_decoration_line = match (has_underline, has_overline, has_line_through) {
                (false, false, false) => TextDecorationLine::None,
                (true, false, false) => TextDecorationLine::Underline,
                (false, true, false) => TextDecorationLine::Overline,
                (false, false, true) => TextDecorationLine::LineThrough,
                (true, true, false) => TextDecorationLine::UnderlineOverline,
                (true, false, true) => TextDecorationLine::UnderlineLineThrough,
                (false, true, true) => TextDecorationLine::OverlineLineThrough,
                (true, true, true) => TextDecorationLine::UnderlineLineThrough,
            };
        }

        if let Some(text_decoration_color) = style.get("text-decoration-color") {
            dimensions.text_decoration_color = Color::parse(text_decoration_color).unwrap_or(Color::new(0.0, 0.0, 0.0, 1.0));
        } else {
            dimensions.text_decoration_color = Color::new(0.0, 0.0, 0.0, 1.0);
        }

        if let Some(text_decoration_style) = style.get("text-decoration-style") {
            match text_decoration_style.trim() {
                "solid" => dimensions.text_decoration_style = BorderStyle::Solid,
                "double" => dimensions.text_decoration_style = BorderStyle::Double,
                "dotted" => dimensions.text_decoration_style = BorderStyle::Dotted,
                "dashed" => dimensions.text_decoration_style = BorderStyle::Dashed,
                "wavy" => dimensions.text_decoration_style = BorderStyle::Dotted,
                _ => dimensions.text_decoration_style = BorderStyle::Solid,
            }
        } else {
            dimensions.text_decoration_style = BorderStyle::Solid;
        }

        if let Some(text_overflow) = style.get("text-overflow") {
            match text_overflow.trim() {
                "clip" => dimensions.text_overflow = TextOverflow::Clip,
                "ellipsis" => dimensions.text_overflow = TextOverflow::Ellipsis,
                _ => {}
            }
        }

        if let Some(opacity) = style.get("opacity") {
            if let Ok(value) = opacity.trim().parse::<f32>() {
                dimensions.opacity = value.clamp(0.0, 1.0);
            } else if opacity.trim() == "1" || opacity.trim() == "1.0" {
                dimensions.opacity = 1.0;
            } else if opacity.trim() == "0" || opacity.trim() == "0.0" {
                dimensions.opacity = 0.0;
            } else {
                dimensions.opacity = 1.0;
            }
        } else {
            dimensions.opacity = 1.0;
        }

        if let Some(mix_blend_mode) = style.get("mix-blend-mode") {
            match mix_blend_mode.trim() {
                "normal" => dimensions.mix_blend_mode = BlendMode::Normal,
                "multiply" => dimensions.mix_blend_mode = BlendMode::Multiply,
                "screen" => dimensions.mix_blend_mode = BlendMode::Screen,
                "overlay" => dimensions.mix_blend_mode = BlendMode::Overlay,
                "darken" => dimensions.mix_blend_mode = BlendMode::Darken,
                "lighten" => dimensions.mix_blend_mode = BlendMode::Lighten,
                "color-dodge" => dimensions.mix_blend_mode = BlendMode::ColorDodge,
                "color-burn" => dimensions.mix_blend_mode = BlendMode::ColorBurn,
                "hard-light" => dimensions.mix_blend_mode = BlendMode::HardLight,
                "soft-light" => dimensions.mix_blend_mode = BlendMode::SoftLight,
                "difference" => dimensions.mix_blend_mode = BlendMode::Difference,
                "exclusion" => dimensions.mix_blend_mode = BlendMode::Exclusion,
                _ => {}
            }
        }

        if let Some(filter) = style.get("filter") {
            let filter_str = filter.trim();
            if filter_str != "none" && !filter_str.is_empty() {
                let filters: Vec<&str> = filter_str.split_whitespace().collect();
                for f in &filters {
                    let f_lower = f.to_lowercase();
                    if f_lower.starts_with("blur(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[5..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "blur".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("brightness(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[11..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "brightness".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("contrast(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[9..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "contrast".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("grayscale(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[10..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "grayscale".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("sepia(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[6..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "sepia".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("saturate(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[9..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "saturate".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("hue-rotate(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[11..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "hue-rotate".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("invert(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[7..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "invert".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("opacity(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[8..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.filters.push(FilterValue { filter_type: "opacity".to_string(), value: val });
                        }
                    }
                }
            }
        }

        if let Some(isolation) = style.get("isolation") {
            dimensions.isolation = if isolation.trim() == "isolate" {
                Isolation::Isolate
            } else {
                Isolation::Auto
            };
        }

        if let Some(backdrop_filter) = style.get("backdrop-filter") {
            let filter_str = backdrop_filter.trim();
            if filter_str != "none" && !filter_str.is_empty() {
                let filters: Vec<&str> = filter_str.split_whitespace().collect();
                for f in &filters {
                    let f_lower = f.to_lowercase();
                    if f_lower.starts_with("blur(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[5..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.backdrop_filters.push(FilterValue { filter_type: "blur".to_string(), value: val });
                        }
                    } else if f_lower.starts_with("brightness(") && f_lower.ends_with(')') {
                        let value_str = &f_lower[11..f_lower.len()-1];
                        if let Ok(val) = value_str.parse::<f32>() {
                            dimensions.backdrop_filters.push(FilterValue { filter_type: "brightness".to_string(), value: val });
                        }
                    }
                }
            }
        }

        if let Some(scroll_behavior) = style.get("scroll-behavior") {
            match scroll_behavior.trim() {
                "auto" => dimensions.scroll_behavior = ScrollBehavior::Auto,
                "smooth" => dimensions.scroll_behavior = ScrollBehavior::Smooth,
                _ => {}
            }
        }

        if let Some(overscroll_behavior) = style.get("overscroll-behavior") {
            match overscroll_behavior.trim() {
                "auto" => dimensions.overscroll_behavior = OverscrollBehavior::Auto,
                "contain" => dimensions.overscroll_behavior = OverscrollBehavior::Contain,
                "none" => dimensions.overscroll_behavior = OverscrollBehavior::None,
                _ => {}
            }
        }

        if let Some(scroll_snap_type) = style.get("scroll-snap-type") {
            match scroll_snap_type.trim() {
                "none" => dimensions.scroll_snap_type = ScrollSnapType::None,
                "x" => dimensions.scroll_snap_type = ScrollSnapType::X,
                "y" => dimensions.scroll_snap_type = ScrollSnapType::Y,
                "block" => dimensions.scroll_snap_type = ScrollSnapType::Block,
                "inline" => dimensions.scroll_snap_type = ScrollSnapType::Inline,
                "both" => dimensions.scroll_snap_type = ScrollSnapType::Both,
                _ => {}
            }
        }

        if let Some(scroll_snap_align) = style.get("scroll-snap-align") {
            match scroll_snap_align.trim() {
                "none" => dimensions.scroll_snap_align = ScrollSnapAlign::None,
                "start" => dimensions.scroll_snap_align = ScrollSnapAlign::Start,
                "center" => dimensions.scroll_snap_align = ScrollSnapAlign::Center,
                "end" => dimensions.scroll_snap_align = ScrollSnapAlign::End,
                _ => {}
            }
        }

        if let Some(image_rendering) = style.get("image-rendering") {
            match image_rendering.trim() {
                "auto" => dimensions.image_rendering = ImageRendering::Auto,
                "crisp-edges" => dimensions.image_rendering = ImageRendering::CrispEdges,
                "pixelated" => dimensions.image_rendering = ImageRendering::Pixelated,
                "smooth" => dimensions.image_rendering = ImageRendering::Smooth,
                "high-quality" | "-webkit-optimize-contrast" => dimensions.image_rendering = ImageRendering::HighQuality,
                "optimize-speed" | "-webkit-smoothing" => dimensions.image_rendering = ImageRendering::OptimizeSpeed,
                "optimize-quality" | "o-pixelated" => dimensions.image_rendering = ImageRendering::OptimizeQuality,
                _ => {}
            }
        }

        if let Some(shape_rendering) = style.get("shape-rendering") {
            match shape_rendering.trim() {
                "auto" => dimensions.shape_rendering = ShapeRendering::Auto,
                "optimizespeed" => dimensions.shape_rendering = ShapeRendering::OptimizeSpeed,
                "crispedges" => dimensions.shape_rendering = ShapeRendering::CrispEdges,
                "geometricprecision" => dimensions.shape_rendering = ShapeRendering::GeometricPrecision,
                _ => {}
            }
        }

        if let Some(text_rendering) = style.get("text-rendering") {
            match text_rendering.trim() {
                "auto" => dimensions.text_rendering = TextRendering::Auto,
                "optimizespeed" => dimensions.text_rendering = TextRendering::OptimizeSpeed,
                "optimizelegibility" => dimensions.text_rendering = TextRendering::OptimizeLegibility,
                "geometricprecision" => dimensions.text_rendering = TextRendering::GeometricPrecision,
                _ => {}
            }
        }

        if let Some(mask_image) = style.get("mask-image") {
            if mask_image.trim() != "none" && !mask_image.trim().is_empty() {
                dimensions.mask_image = Some(MaskImage {
                    image: mask_image.trim().to_string(),
                    mode: "alpha".to_string(),
                    position: None,
                    size: None,
                    repeat: None,
                });
                
                if let Some(mask_mode) = style.get("mask-mode") {
                    if let Some(ref mut mask) = dimensions.mask_image {
                        mask.mode = mask_mode.trim().to_string();
                    }
                }
                
                if let Some(mask_position) = style.get("mask-position") {
                    if let Some(ref mut mask) = dimensions.mask_image {
                        mask.position = Some(mask_position.trim().to_string());
                    }
                }
                
                if let Some(mask_size) = style.get("mask-size") {
                    if let Some(ref mut mask) = dimensions.mask_image {
                        mask.size = Some(mask_size.trim().to_string());
                    }
                }
                
                if let Some(mask_repeat) = style.get("mask-repeat") {
                    if let Some(ref mut mask) = dimensions.mask_image {
                        mask.repeat = Some(mask_repeat.trim().to_string());
                    }
                }
            } else {
                dimensions.mask_image = None;
            }
        }

        if let Some(will_change) = style.get("will-change") {
            match will_change.trim() {
                "auto" => dimensions.will_change = WillChange::Auto,
                "contents" => dimensions.will_change = WillChange::Contents,
                "scroll-position" => dimensions.will_change = WillChange::ScrollPosition,
                "transform" => dimensions.will_change = WillChange::Transform,
                "opacity" => dimensions.will_change = WillChange::Opacity,
                "top" => dimensions.will_change = WillChange::Top,
                "left" => dimensions.will_change = WillChange::Left,
                "right" => dimensions.will_change = WillChange::Right,
                "bottom" => dimensions.will_change = WillChange::Bottom,
                _ => dimensions.will_change = WillChange::Auto
            }
        }

        if let Some(background_blend_mode) = style.get("background-blend-mode") {
            match background_blend_mode.trim() {
                "normal" => dimensions.background_blend_mode = BackgroundBlendMode::Normal,
                "multiply" => dimensions.background_blend_mode = BackgroundBlendMode::Multiply,
                "screen" => dimensions.background_blend_mode = BackgroundBlendMode::Screen,
                "overlay" => dimensions.background_blend_mode = BackgroundBlendMode::Overlay,
                "darken" => dimensions.background_blend_mode = BackgroundBlendMode::Darken,
                "lighten" => dimensions.background_blend_mode = BackgroundBlendMode::Lighten,
                "color-dodge" => dimensions.background_blend_mode = BackgroundBlendMode::ColorDodge,
                "color-burn" => dimensions.background_blend_mode = BackgroundBlendMode::ColorBurn,
                "hard-light" => dimensions.background_blend_mode = BackgroundBlendMode::HardLight,
                "soft-light" => dimensions.background_blend_mode = BackgroundBlendMode::SoftLight,
                "difference" => dimensions.background_blend_mode = BackgroundBlendMode::Difference,
                "exclusion" => dimensions.background_blend_mode = BackgroundBlendMode::Exclusion,
                "hue" => dimensions.background_blend_mode = BackgroundBlendMode::Hue,
                "saturation" => dimensions.background_blend_mode = BackgroundBlendMode::Saturation,
                "color" => dimensions.background_blend_mode = BackgroundBlendMode::Color,
                "luminosity" => dimensions.background_blend_mode = BackgroundBlendMode::Luminosity,
                _ => {}
            }
        }

        if let Some(vertical_align) = style.get("vertical-align") {
            match vertical_align.trim() {
                "baseline" => dimensions.vertical_align = VerticalAlign::Baseline,
                "top" => dimensions.vertical_align = VerticalAlign::Top,
                "middle" => dimensions.vertical_align = VerticalAlign::Middle,
                "bottom" => dimensions.vertical_align = VerticalAlign::Bottom,
                "text-top" => dimensions.vertical_align = VerticalAlign::TextTop,
                "text-bottom" => dimensions.vertical_align = VerticalAlign::TextBottom,
                "sub" => dimensions.vertical_align = VerticalAlign::Sub,
                "super" => dimensions.vertical_align = VerticalAlign::Super,
                _ => {}
            }
        }

        if let Some(text_indent) = style.get("text-indent") {
            dimensions.text_indent = self.parse_length(text_indent);
        }

        if let Some(border_radius) = style.get("border-radius") {
            let parts: Vec<&str> = border_radius.split_whitespace().collect();
            match parts.len() {
                1 => {
                    let value = self.parse_length(parts[0]);
                    dimensions.border_radius = BorderRadius::all(value);
                }
                2 => {
                    let v1 = self.parse_length(parts[0]);
                    let v2 = self.parse_length(parts[1]);
                    dimensions.border_radius = BorderRadius::new(v1, v2, v1, v2);
                }
                3 => {
                    let v1 = self.parse_length(parts[0]);
                    let v2 = self.parse_length(parts[1]);
                    let v3 = self.parse_length(parts[2]);
                    dimensions.border_radius = BorderRadius::new(v1, v2, v3, v2);
                }
                4 => {
                    dimensions.border_radius = BorderRadius::new(
                        self.parse_length(parts[0]),
                        self.parse_length(parts[1]),
                        self.parse_length(parts[2]),
                        self.parse_length(parts[3]),
                    );
                }
                _ => {}
            }
        }

        if let Some(box_shadow) = style.get("box-shadow") {
            let shadows = self.parse_box_shadow(box_shadow);
            dimensions.box_shadows = shadows;
        }

        if let Some(list_style_type) = style.get("list-style-type") {
            match list_style_type.trim() {
                "none" => dimensions.list_style_type = ListStyleType::None,
                "disc" => dimensions.list_style_type = ListStyleType::Disc,
                "circle" => dimensions.list_style_type = ListStyleType::Circle,
                "square" => dimensions.list_style_type = ListStyleType::Square,
                "decimal" => dimensions.list_style_type = ListStyleType::Decimal,
                "decimal-leading-zero" => dimensions.list_style_type = ListStyleType::DecimalLeadingZero,
                "lower-roman" => dimensions.list_style_type = ListStyleType::LowerRoman,
                "upper-roman" => dimensions.list_style_type = ListStyleType::UpperRoman,
                "lower-alpha" => dimensions.list_style_type = ListStyleType::LowerAlpha,
                "upper-alpha" => dimensions.list_style_type = ListStyleType::UpperAlpha,
                "lower-greek" => dimensions.list_style_type = ListStyleType::LowerGreek,
                "lower-latin" => dimensions.list_style_type = ListStyleType::LowerLatin,
                "upper-latin" => dimensions.list_style_type = ListStyleType::UpperLatin,
                _ => {}
            }
        }

        if let Some(list_style_position) = style.get("list-style-position") {
            match list_style_position.trim() {
                "inside" => dimensions.list_style_position = ListStylePosition::Inside,
                "outside" => dimensions.list_style_position = ListStylePosition::Outside,
                _ => {}
            }
        }

        if let Some(list_style) = style.get("list-style") {
            let parts: Vec<&str> = list_style.split_whitespace().collect();
            for part in parts {
                match part.trim() {
                    "none" => dimensions.list_style_type = ListStyleType::None,
                    "disc" => dimensions.list_style_type = ListStyleType::Disc,
                    "circle" => dimensions.list_style_type = ListStyleType::Circle,
                    "square" => dimensions.list_style_type = ListStyleType::Square,
                    "decimal" => dimensions.list_style_type = ListStyleType::Decimal,
                    "decimal-leading-zero" => dimensions.list_style_type = ListStyleType::DecimalLeadingZero,
                    "lower-roman" => dimensions.list_style_type = ListStyleType::LowerRoman,
                    "upper-roman" => dimensions.list_style_type = ListStyleType::UpperRoman,
                    "lower-alpha" => dimensions.list_style_type = ListStyleType::LowerAlpha,
                    "upper-alpha" => dimensions.list_style_type = ListStyleType::UpperAlpha,
                    "lower-greek" => dimensions.list_style_type = ListStyleType::LowerGreek,
                    "lower-latin" => dimensions.list_style_type = ListStyleType::LowerLatin,
                    "upper-latin" => dimensions.list_style_type = ListStyleType::UpperLatin,
                    "inside" => dimensions.list_style_position = ListStylePosition::Inside,
                    "outside" => dimensions.list_style_position = ListStylePosition::Outside,
                    _ => {}
                }
            }
        }

        if let Some(text_transform) = style.get("text-transform") {
            match text_transform.trim() {
                "none" => dimensions.text_transform = TextTransform::None,
                "capitalize" => dimensions.text_transform = TextTransform::Capitalize,
                "uppercase" => dimensions.text_transform = TextTransform::Uppercase,
                "lowercase" => dimensions.text_transform = TextTransform::Lowercase,
                "full-width" => dimensions.text_transform = TextTransform::FullWidth,
                _ => {}
            }
        }

        if let Some(tab_size) = style.get("tab-size") {
            let value = tab_size.trim();
            if value.ends_with("px") || value.ends_with("em") || value.ends_with("rem") {
                dimensions.tab_size = self.parse_length(value);
            } else if let Ok(spaces) = value.parse::<f32>() {
                let font_size = self.get_font_size(style);
                dimensions.tab_size = spaces * font_size * 0.5;
            }
        }

        if let Some(outline_width) = style.get("outline-width") {
            dimensions.outline.width = self.parse_length(outline_width);
        }

        if let Some(outline_style) = style.get("outline-style") {
            match outline_style.trim() {
                "none" => dimensions.outline.style = OutlineStyle::None,
                "solid" => dimensions.outline.style = OutlineStyle::Solid,
                "dotted" => dimensions.outline.style = OutlineStyle::Dotted,
                "dashed" => dimensions.outline.style = OutlineStyle::Dashed,
                "double" => dimensions.outline.style = OutlineStyle::Double,
                "groove" => dimensions.outline.style = OutlineStyle::Groove,
                "ridge" => dimensions.outline.style = OutlineStyle::Ridge,
                "inset" => dimensions.outline.style = OutlineStyle::Inset,
                "outset" => dimensions.outline.style = OutlineStyle::Outset,
                _ => {}
            }
        }

        if let Some(outline_offset) = style.get("outline-offset") {
            dimensions.outline.offset = self.parse_length(outline_offset);
        }

        if let Some(outline) = style.get("outline") {
            let parts: Vec<&str> = outline.split_whitespace().collect();
            for part in parts {
                if part.ends_with("px") || part.ends_with("em") {
                    dimensions.outline.width = self.parse_length(part);
                } else {
                    match part.trim() {
                        "none" => dimensions.outline.style = OutlineStyle::None,
                        "solid" => dimensions.outline.style = OutlineStyle::Solid,
                        "dotted" => dimensions.outline.style = OutlineStyle::Dotted,
                        "dashed" => dimensions.outline.style = OutlineStyle::Dashed,
                        "double" => dimensions.outline.style = OutlineStyle::Double,
                        "groove" => dimensions.outline.style = OutlineStyle::Groove,
                        "ridge" => dimensions.outline.style = OutlineStyle::Ridge,
                        "inset" => dimensions.outline.style = OutlineStyle::Inset,
                        "outset" => dimensions.outline.style = OutlineStyle::Outset,
                        _ => {}
                    }
                }
            }
        }

        if let Some(user_select) = style.get("user-select") {
            match user_select.trim() {
                "auto" => dimensions.user_select = UserSelect::Auto,
                "none" => dimensions.user_select = UserSelect::None,
                "text" => dimensions.user_select = UserSelect::Text,
                "all" => dimensions.user_select = UserSelect::All,
                "contain" => dimensions.user_select = UserSelect::Contain,
                _ => {}
            }
        }

        dimensions
    }

    fn parse_box_shadow(&self, value: &str) -> Vec<BoxShadow> {
        let mut shadows = Vec::new();
        
        for shadow_str in value.split(',') {
            let parts: Vec<&str> = shadow_str.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }
            
            let mut shadow = BoxShadow::default();
            shadow.color_a = 1.0;
            
            let mut offset_x: Option<f32> = None;
            let mut offset_y: Option<f32> = None;
            let mut blur_radius: Option<f32> = None;
            let mut spread_radius: Option<f32> = None;
            
            for part in parts {
                if part == "inset" {
                    shadow.inset = true;
                } else if part.starts_with('#') || part.starts_with("rgb") || part.starts_with("hsl") {
                    self.parse_color_to_shadow(part, &mut shadow);
                } else if offset_x.is_none() {
                    offset_x = Some(self.parse_length(part));
                } else if offset_y.is_none() {
                    offset_y = Some(self.parse_length(part));
                } else if blur_radius.is_none() {
                    blur_radius = Some(self.parse_length(part));
                } else if spread_radius.is_none() {
                    spread_radius = Some(self.parse_length(part));
                }
            }
            
            shadow.offset_x = offset_x.unwrap_or(0.0);
            shadow.offset_y = offset_y.unwrap_or(0.0);
            shadow.blur_radius = blur_radius.unwrap_or(0.0);
            shadow.spread_radius = spread_radius.unwrap_or(0.0);
            
            shadows.push(shadow);
        }
        
        shadows
    }
    
    fn parse_color_to_shadow(&self, color: &str, shadow: &mut BoxShadow) {
        if color.starts_with('#') {
            let hex = color.trim_start_matches('#');
            if hex.len() == 6 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    u8::from_str_radix(&hex[0..2], 16),
                    u8::from_str_radix(&hex[2..4], 16),
                    u8::from_str_radix(&hex[4..6], 16),
                ) {
                    shadow.color_r = r as f32 / 255.0;
                    shadow.color_g = g as f32 / 255.0;
                    shadow.color_b = b as f32 / 255.0;
                    shadow.color_a = 1.0;
                }
            } else if hex.len() == 3 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    u8::from_str_radix(&hex[0..1].repeat(2), 16),
                    u8::from_str_radix(&hex[1..2].repeat(2), 16),
                    u8::from_str_radix(&hex[2..3].repeat(2), 16),
                ) {
                    shadow.color_r = r as f32 / 255.0;
                    shadow.color_g = g as f32 / 255.0;
                    shadow.color_b = b as f32 / 255.0;
                    shadow.color_a = 1.0;
                }
            }
        }
    }

    fn parse_border(&self, style: &ComputedStyle) -> EdgeValues {
        let mut edges = self.parse_edge_values(style, "border-width");
        
        if let Some(value) = style.get("border") {
            let parts: Vec<&str> = value.split_whitespace().collect();
            if !parts.is_empty() {
                let width = self.parse_length(parts[0]);
                if edges.top == 0.0 && edges.right == 0.0 && edges.bottom == 0.0 && edges.left == 0.0 {
                    edges = EdgeValues::all(width);
                }
            }
        }
        
        edges
    }

    fn parse_position(&self, style: &ComputedStyle) -> Position {
        let mut position = Position::default();

        if let Some(top) = style.get("top") {
            position.top = Some(self.parse_length(top));
        }
        if let Some(right) = style.get("right") {
            position.right = Some(self.parse_length(right));
        }
        if let Some(bottom) = style.get("bottom") {
            position.bottom = Some(self.parse_length(bottom));
        }
        if let Some(left) = style.get("left") {
            position.left = Some(self.parse_length(left));
        }

        position
    }

    fn parse_transform(&self, value: &str) -> Transform {
        let mut transform = Transform::new();
        let value = value.trim();
        
        let mut pos = 0;
        let chars: Vec<char> = value.chars().collect();
        
        while pos < chars.len() {
            while pos < chars.len() && chars[pos].is_whitespace() {
                pos += 1;
            }
            
            if pos >= chars.len() {
                break;
            }
            
            let mut func_name = String::new();
            while pos < chars.len() && chars[pos].is_alphabetic() || (pos < chars.len() && chars[pos] == '-') {
                if chars[pos].is_alphabetic() || chars[pos] == '-' {
                    func_name.push(chars[pos]);
                    pos += 1;
                } else {
                    break;
                }
            }
            
            while pos < chars.len() && chars[pos].is_whitespace() {
                pos += 1;
            }
            
            if pos >= chars.len() || chars[pos] != '(' {
                continue;
            }
            pos += 1;
            
            let mut args_str = String::new();
            let mut paren_count = 1;
            while pos < chars.len() && paren_count > 0 {
                if chars[pos] == '(' {
                    paren_count += 1;
                } else if chars[pos] == ')' {
                    paren_count -= 1;
                    if paren_count == 0 {
                        pos += 1;
                        break;
                    }
                }
                if paren_count > 0 {
                    args_str.push(chars[pos]);
                }
                pos += 1;
            }
            
            let args: Vec<&str> = args_str.split(',').map(|s| s.trim()).collect();
            
            match func_name.as_str() {
                "translate" | "translateX" | "translateY" => {
                    if func_name == "translate" && !args.is_empty() {
                        transform.translate_x = self.parse_length(args[0]);
                        if args.len() >= 2 {
                            transform.translate_y = self.parse_length(args[1]);
                        }
                    } else if func_name == "translateX" && !args.is_empty() {
                        transform.translate_x = self.parse_length(args[0]);
                    } else if func_name == "translateY" && !args.is_empty() {
                        transform.translate_y = self.parse_length(args[0]);
                    }
                }
                "rotate" => {
                    if !args.is_empty() {
                        let angle = args[0].trim();
                        let deg = if angle.ends_with("deg") {
                            angle.trim_end_matches("deg").parse().unwrap_or(0.0)
                        } else if angle.ends_with("rad") {
                            let rad: f32 = angle.trim_end_matches("rad").parse().unwrap_or(0.0);
                            rad.to_degrees()
                        } else {
                            angle.parse().unwrap_or(0.0)
                        };
                        transform.rotate = deg;
                    }
                }
                "scale" | "scaleX" | "scaleY" => {
                    if func_name == "scale" && !args.is_empty() {
                        let sx = args[0].parse().unwrap_or(1.0);
                        transform.scale_x = sx;
                        transform.scale_y = if args.len() >= 2 {
                            args[1].parse().unwrap_or(sx)
                        } else {
                            sx
                        };
                    } else if func_name == "scaleX" && !args.is_empty() {
                        transform.scale_x = args[0].parse().unwrap_or(1.0);
                    } else if func_name == "scaleY" && !args.is_empty() {
                        transform.scale_y = args[0].parse().unwrap_or(1.0);
                    }
                }
                "skew" | "skewX" | "skewY" => {
                    if func_name == "skew" && !args.is_empty() {
                        let angle = args[0].trim();
                        let deg = if angle.ends_with("deg") {
                            angle.trim_end_matches("deg").parse().unwrap_or(0.0)
                        } else {
                            angle.parse().unwrap_or(0.0)
                        };
                        transform.skew_x = deg;
                        if args.len() >= 2 {
                            let angle2 = args[1].trim();
                            transform.skew_y = if angle2.ends_with("deg") {
                                angle2.trim_end_matches("deg").parse().unwrap_or(0.0)
                            } else {
                                angle2.parse().unwrap_or(0.0)
                            };
                        }
                    } else if func_name == "skewX" && !args.is_empty() {
                        let angle = args[0].trim();
                        transform.skew_x = if angle.ends_with("deg") {
                            angle.trim_end_matches("deg").parse().unwrap_or(0.0)
                        } else {
                            angle.parse().unwrap_or(0.0)
                        };
                    } else if func_name == "skewY" && !args.is_empty() {
                        let angle = args[0].trim();
                        transform.skew_y = if angle.ends_with("deg") {
                            angle.trim_end_matches("deg").parse().unwrap_or(0.0)
                        } else {
                            angle.parse().unwrap_or(0.0)
                        };
                    }
                }
                _ => {}
            }
        }
        
        transform
    }

    fn get_position_type(&self, style: &ComputedStyle) -> PositionType {
        match style.get("position") {
            Some(value) => match value.as_str() {
                "static" => PositionType::Static,
                "relative" => PositionType::Relative,
                "absolute" => PositionType::Absolute,
                "fixed" => PositionType::Fixed,
                "sticky" => PositionType::Sticky,
                _ => PositionType::Static,
            },
            None => PositionType::Static,
        }
    }

    fn parse_edge_values(&self, style: &ComputedStyle, property: &str) -> EdgeValues {
        let font_size = self.get_font_size(style);
        self.parse_edge_values_with_font_size(style, property, font_size)
    }

    fn parse_edge_values_with_font_size(&self, style: &ComputedStyle, property: &str, font_size: f32) -> EdgeValues {
        let mut edges = EdgeValues::default();

        if let Some(value) = style.get(property) {
            let parts: Vec<&str> = value.split_whitespace().collect();
            match parts.len() {
                1 => {
                    let v = self.parse_length_with_font_size(parts[0], font_size);
                    let is_auto = parts[0].trim() == "auto";
                    let is_percent = parts[0].trim().ends_with('%');
                    edges = EdgeValues { 
                        top: v, right: v, bottom: v, left: v, 
                        top_auto: is_auto, right_auto: is_auto, bottom_auto: is_auto, left_auto: is_auto,
                        top_percent: is_percent, right_percent: is_percent, bottom_percent: is_percent, left_percent: is_percent,
                    };
                }
                2 => {
                    let v1 = self.parse_length_with_font_size(parts[0], font_size);
                    let v2 = self.parse_length_with_font_size(parts[1], font_size);
                    let is_auto_v = parts[0].trim() == "auto";
                    let is_auto_h = parts[1].trim() == "auto";
                    let is_percent_v = parts[0].trim().ends_with('%');
                    let is_percent_h = parts[1].trim().ends_with('%');
                    edges = EdgeValues { 
                        top: v1, right: v2, bottom: v1, left: v2, 
                        top_auto: is_auto_v, right_auto: is_auto_h, bottom_auto: is_auto_v, left_auto: is_auto_h,
                        top_percent: is_percent_v, right_percent: is_percent_h, bottom_percent: is_percent_v, left_percent: is_percent_h,
                    };
                }
                4 => {
                    edges = EdgeValues {
                        top: self.parse_length_with_font_size(parts[0], font_size),
                        right: self.parse_length_with_font_size(parts[1], font_size),
                        bottom: self.parse_length_with_font_size(parts[2], font_size),
                        left: self.parse_length_with_font_size(parts[3], font_size),
                        top_auto: parts[0].trim() == "auto",
                        right_auto: parts[1].trim() == "auto",
                        bottom_auto: parts[2].trim() == "auto",
                        left_auto: parts[3].trim() == "auto",
                        top_percent: parts[0].trim().ends_with('%'),
                        right_percent: parts[1].trim().ends_with('%'),
                        bottom_percent: parts[2].trim().ends_with('%'),
                        left_percent: parts[3].trim().ends_with('%'),
                    };
                }
                _ => {}
            }
        }

        if let Some(value) = style.get(&format!("{}-top", property)) {
            edges.top = self.parse_length_with_font_size(value, font_size);
            edges.top_auto = value.trim() == "auto";
            edges.top_percent = value.trim().ends_with('%');
        }
        if let Some(value) = style.get(&format!("{}-right", property)) {
            edges.right = self.parse_length_with_font_size(value, font_size);
            edges.right_auto = value.trim() == "auto";
            edges.right_percent = value.trim().ends_with('%');
        }
        if let Some(value) = style.get(&format!("{}-bottom", property)) {
            edges.bottom = self.parse_length_with_font_size(value, font_size);
            edges.bottom_auto = value.trim() == "auto";
            edges.bottom_percent = value.trim().ends_with('%');
        }
        if let Some(value) = style.get(&format!("{}-left", property)) {
            edges.left = self.parse_length_with_font_size(value, font_size);
            edges.left_auto = value.trim() == "auto";
            edges.left_percent = value.trim().ends_with('%');
        }

        edges
    }

    fn get_box_sizing(&self, style: &ComputedStyle) -> BoxSizing {
        match style.get("box-sizing") {
            Some(value) => match value.as_str() {
                "content-box" => BoxSizing::ContentBox,
                "border-box" => BoxSizing::BorderBox,
                _ => BoxSizing::ContentBox,
            },
            None => BoxSizing::ContentBox,
        }
    }

    fn get_font_size(&self, style: &ComputedStyle) -> f32 {
        match style.get("font-size") {
            Some(value) => self.parse_length(value),
            None => {
                if style.get("font-family").map(|f| f.contains("monospace")).unwrap_or(false) {
                    13.0
                } else {
                    16.0
                }
            }
        }
    }

    fn get_line_height(&self, style: &ComputedStyle, font_size: f32) -> f32 {
        match style.get("line-height") {
            Some(value) => {
                if value.ends_with("px") {
                    self.parse_length(value)
                } else if value == "normal" {
                    font_size * 1.2
                } else if let Ok(ratio) = value.parse::<f32>() {
                    font_size * ratio
                } else {
                    font_size * 1.2
                }
            }
            None => font_size * 1.2,
        }
    }

    fn get_text_content(&self, layout_box: &LayoutBox) -> String {
        match &layout_box.box_type {
            BoxType::AnonymousBlock { text } => text.clone(),
            _ => String::new(),
        }
    }

    fn parse_length(&self, value: &str) -> f32 {
        self.parse_length_with_font_size(value, 16.0)
    }

    fn parse_length_with_font_size(&self, value: &str, font_size: f32) -> f32 {
        let value = value.trim();

        if value == "auto" {
            return 0.0;
        }

        if value.starts_with("calc(") && value.ends_with(')') {
            if let Some(result) = self.parse_calc(value, 800.0) {
                return result;
            }
            return 0.0;
        }

        if value.starts_with("clamp(") && value.ends_with(')') {
            if let Some(result) = self.parse_clamp(value, 800.0) {
                return result;
            }
            return 0.0;
        }

        if value.starts_with("min(") && value.ends_with(')') {
            if let Some(result) = self.parse_min_max(value, 800.0, true) {
                return result;
            }
            return 0.0;
        }

        if value.starts_with("max(") && value.ends_with(')') {
            if let Some(result) = self.parse_min_max(value, 800.0, false) {
                return result;
            }
            return 0.0;
        }

        if value.ends_with("px") {
            return value.trim_end_matches("px").parse().unwrap_or(0.0);
        }

        if value.ends_with('%') {
            let percent: f32 = value.trim_end_matches('%').parse().unwrap_or(0.0);
            return -percent;
        }

        if value.ends_with("em") {
            let em: f32 = value.trim_end_matches("em").parse().unwrap_or(1.0);
            return em * font_size;
        }

        if value.ends_with("rem") {
            let rem: f32 = value.trim_end_matches("rem").parse().unwrap_or(1.0);
            return rem * 16.0;
        }

        if value.ends_with("vw") {
            let vw: f32 = value.trim_end_matches("vw").parse().unwrap_or(0.0);
            return vw * self.viewport_width / 100.0;
        }

        if value.ends_with("vh") {
            let vh: f32 = value.trim_end_matches("vh").parse().unwrap_or(0.0);
            return vh * self.viewport_height / 100.0;
        }

        if value.ends_with("vmin") {
            let vmin: f32 = value.trim_end_matches("vmin").parse().unwrap_or(0.0);
            return vmin * self.viewport_width.min(self.viewport_height) / 100.0;
        }

        if value.ends_with("vmax") {
            let vmax: f32 = value.trim_end_matches("vmax").parse().unwrap_or(0.0);
            return vmax * self.viewport_width.max(self.viewport_height) / 100.0;
        }

        if value.ends_with("pt") {
            let pt: f32 = value.trim_end_matches("pt").parse().unwrap_or(0.0);
            return pt * 1.33333;
        }

        if value.ends_with("cm") {
            let cm: f32 = value.trim_end_matches("cm").parse().unwrap_or(0.0);
            return cm * 37.7953;
        }

        if value.ends_with("mm") {
            let mm: f32 = value.trim_end_matches("mm").parse().unwrap_or(0.0);
            return mm * 3.77953;
        }

        if value.ends_with("in") {
            let inch: f32 = value.trim_end_matches("in").parse().unwrap_or(0.0);
            return inch * 96.0;
        }

        value.parse().unwrap_or(0.0)
    }

    fn parse_calc(&self, value: &str, containing_block_size: f32) -> Option<f32> {
        let value = value.trim();
        
        if !value.starts_with("calc(") || !value.ends_with(')') {
            return None;
        }
        
        let expr = &value[5..value.len()-1];
        let expr = expr.trim();
        
        let mut result = 0.0_f32;
        let mut current_op = '+';
        let mut current_num = String::new();
        let mut current_unit = String::new();
        let mut i = 0;
        let chars: Vec<char> = expr.chars().collect();
        
        while i < chars.len() {
            let c = chars[i];
            
            if c == '+' || c == '-' {
                if !current_num.is_empty() {
                    let num = self.parse_calc_value(&current_num, &current_unit, containing_block_size);
                    result = self.apply_calc_op(result, num, current_op);
                    current_num.clear();
                    current_unit.clear();
                }
                current_op = c;
                i += 1;
            } else if c == '*' || c == '/' {
                if !current_num.is_empty() {
                    let num = self.parse_calc_value(&current_num, &current_unit, containing_block_size);
                    current_num.clear();
                    current_unit.clear();
                    
                    i += 1;
                    while i < chars.len() && chars[i].is_whitespace() {
                        i += 1;
                    }
                    
                    let mut next_num = String::new();
                    let mut next_unit = String::new();
                    while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '+' && chars[i] != '-' && chars[i] != '*' && chars[i] != '/' {
                        if chars[i].is_ascii_digit() || chars[i] == '.' {
                            next_num.push(chars[i]);
                        } else {
                            next_unit.push(chars[i]);
                        }
                        i += 1;
                    }
                    
                    let next_val = self.parse_calc_value(&next_num, &next_unit, containing_block_size);
                    let combined = if c == '*' { num * next_val } else { num / next_val };
                    result = self.apply_calc_op(result, combined, current_op);
                    current_op = '+';
                } else {
                    i += 1;
                }
            } else if c.is_whitespace() {
                if !current_num.is_empty() && current_unit.is_empty() {
                    i += 1;
                    while i < chars.len() && chars[i].is_whitespace() {
                        i += 1;
                    }
                    while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '+' && chars[i] != '-' && chars[i] != '*' && chars[i] != '/' {
                        current_unit.push(chars[i]);
                        i += 1;
                    }
                    continue;
                }
                i += 1;
            } else if c.is_ascii_digit() || c == '.' {
                current_num.push(c);
                i += 1;
            } else {
                current_unit.push(c);
                i += 1;
            }
        }
        
        if !current_num.is_empty() {
            let num = self.parse_calc_value(&current_num, &current_unit, containing_block_size);
            result = self.apply_calc_op(result, num, current_op);
        }
        
        Some(result)
    }

    fn parse_calc_value(&self, num_str: &str, unit: &str, containing_block_size: f32) -> f32 {
        let num: f32 = num_str.parse().unwrap_or(0.0);
        match unit.trim() {
            "px" => num,
            "%" => num / 100.0 * containing_block_size,
            "em" => num * 16.0,
            "rem" => num * 16.0,
            "vw" => num * self.viewport_width / 100.0,
            "vh" => num * self.viewport_height / 100.0,
            "vmin" => num * self.viewport_width.min(self.viewport_height) / 100.0,
            "vmax" => num * self.viewport_width.max(self.viewport_height) / 100.0,
            "" => num,
            _ => num,
        }
    }

    fn apply_calc_op(&self, a: f32, b: f32, op: char) -> f32 {
        match op {
            '+' => a + b,
            '-' => a - b,
            _ => a,
        }
    }

    fn parse_clamp(&self, value: &str, _containing_block_size: f32) -> Option<f32> {
        if !value.starts_with("clamp(") || !value.ends_with(')') {
            return None;
        }

        let inner = &value[6..value.len()-1];
        let parts: Vec<&str> = inner.split(',').collect();

        if parts.len() != 3 {
            return None;
        }

        let min_val = self.parse_length_with_font_size(parts[0].trim(), 16.0);
        let preferred_val = self.parse_length_with_font_size(parts[1].trim(), 16.0);
        let max_val = self.parse_length_with_font_size(parts[2].trim(), 16.0);

        Some(preferred_val.clamp(min_val, max_val))
    }

    fn parse_min_max(&self, value: &str, _containing_block_size: f32, is_min: bool) -> Option<f32> {
        let func_name = if is_min { "min(" } else { "max(" };
        let name_len = func_name.len();

        if !value.starts_with(func_name) || !value.ends_with(')') {
            return None;
        }

        let inner = &value[name_len..value.len()-1];
        let parts: Vec<&str> = inner.split(',').collect();

        if parts.is_empty() {
            return None;
        }

        let values: Vec<f32> = parts.iter()
            .map(|p| self.parse_length_with_font_size(p.trim(), 16.0))
            .collect();

        if is_min {
            Some(values.into_iter().fold(f32::INFINITY, f32::min))
        } else {
            Some(values.into_iter().fold(f32::NEG_INFINITY, f32::max))
        }
    }

    fn parse_content_value(value: &str) -> String {
        let value = value.trim();

        if value.starts_with('"') && value.ends_with('"') {
            return value[1..value.len()-1].to_string();
        }

        if value.starts_with('\'') && value.ends_with('\'') {
            return value[1..value.len()-1].to_string();
        }

        if value == "normal" || value == "none" {
            return String::new();
        }

        if value.contains("attr(") {
            if let Some(start) = value.find("attr(") {
                if let Some(end) = value.find(')') {
                    return format!("[{}]", &value[start + 5..end]);
                }
            }
        }

        if value.contains("counter(") || value.contains("counters(") {
            return "[counter]".to_string();
        }

        if value.contains("url(") {
            if let Some(start) = value.find("url(") {
                if let Some(end) = value.find(')') {
                    return format!("🖼️ {}", &value[start + 4..end]);
                }
            }
        }

        match value {
            "open-quote" => "\"".to_string(),
            "close-quote" => "\"".to_string(),
            "no-open-quote" => String::new(),
            "no-close-quote" => String::new(),
            _ => value.to_string()
        }
    }

    fn resolve_percentage(&self, value: f32, containing_block_size: f32) -> f32 {
        if value < 0.0 && value > -10000.0 {
            let percent = -value;
            percent / 100.0 * containing_block_size
        } else {
            value
        }
    }

    fn parse_length_with_calc(&self, value: &str, containing_block_size: f32) -> f32 {
        let value = value.trim();
        
        if let Some(result) = self.parse_calc(value, containing_block_size) {
            return result;
        }
        
        self.parse_length_with_containing_block(value, containing_block_size)
    }

    fn resolve_edge_percentages(&self, edges: EdgeValues, containing_block_size: f32) -> EdgeValues {
        EdgeValues {
            top: if edges.top_percent { -edges.top / 100.0 * containing_block_size } else { edges.top },
            right: if edges.right_percent { -edges.right / 100.0 * containing_block_size } else { edges.right },
            bottom: if edges.bottom_percent { -edges.bottom / 100.0 * containing_block_size } else { edges.bottom },
            left: if edges.left_percent { -edges.left / 100.0 * containing_block_size } else { edges.left },
            top_auto: edges.top_auto,
            right_auto: edges.right_auto,
            bottom_auto: edges.bottom_auto,
            left_auto: edges.left_auto,
            top_percent: false,
            right_percent: false,
            bottom_percent: false,
            left_percent: false,
        }
    }

    fn parse_length_with_containing_block(&self, value: &str, containing_block_size: f32) -> f32 {
        let value = value.trim();

        if value == "auto" {
            return 0.0;
        }

        if value.ends_with("px") {
            return value.trim_end_matches("px").parse().unwrap_or(0.0);
        }

        if value.ends_with('%') {
            let percent: f32 = value.trim_end_matches('%').parse().unwrap_or(0.0);
            return percent / 100.0 * containing_block_size;
        }

        if value.ends_with("em") {
            let em: f32 = value.trim_end_matches("em").parse().unwrap_or(1.0);
            return em * 16.0;
        }

        if value.ends_with("rem") {
            let rem: f32 = value.trim_end_matches("rem").parse().unwrap_or(1.0);
            return rem * 16.0;
        }

        value.parse().unwrap_or(0.0)
    }

    fn apply_size_constraints(&self, width: f32, height: f32, dimensions: &Dimensions) -> (f32, f32) {
        let constrained_width = if let Some(min_w) = dimensions.min_width {
            width.max(min_w)
        } else {
            width
        };
        
        let constrained_width = if let Some(max_w) = dimensions.max_width {
            constrained_width.min(max_w)
        } else {
            constrained_width
        };
        
        let constrained_height = if let Some(min_h) = dimensions.min_height {
            height.max(min_h)
        } else {
            height
        };
        
        let constrained_height = if let Some(max_h) = dimensions.max_height {
            constrained_height.min(max_h)
        } else {
            constrained_height
        };
        
        (constrained_width, constrained_height)
    }

    fn layout_box(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let position_type = self.get_position_type(&layout_box.style);
        let display = self.get_display_type(&layout_box.style);
        
        if display == DisplayType::None {
            layout_box.content_rect = Rect::new(0.0, 0.0, 0.0, 0.0);
            return;
        }

        if matches!(layout_box.dimensions.content_visibility, ContentVisibility::Hidden) {
            if let Some(width) = layout_box.dimensions.contain_intrinsic_size.width {
                if let Some(height) = layout_box.dimensions.contain_intrinsic_size.height {
                    layout_box.content_rect = Rect::new(
                        containing_block.x + layout_box.dimensions.margin.left,
                        containing_block.y + layout_box.dimensions.margin.top,
                        width,
                        height,
                    );
                    return;
                }
            } else {
                layout_box.content_rect = Rect::new(0.0, 0.0, 0.0, 0.0);
                return;
            }
        }
        
        if position_type == PositionType::Absolute || position_type == PositionType::Fixed {
            self.layout_absolute(layout_box, containing_block);
            return;
        }
        
        if position_type == PositionType::Sticky {
            self.layout_sticky(layout_box, containing_block);
            return;
        }
        
        if display == DisplayType::Flex {
            self.layout_flex(layout_box, containing_block);
            return;
        }
        
        if display == DisplayType::Grid {
            self.layout_grid(layout_box, containing_block);
            return;
        }

        if display == DisplayType::Table {
            self.layout_table(layout_box, containing_block);
            return;
        }

        if display == DisplayType::TableRow {
            self.layout_table_row(layout_box, containing_block);
            return;
        }

        if display == DisplayType::TableCell {
            self.layout_table_cell(layout_box, containing_block);
            return;
        }

        if display == DisplayType::TableColumnGroup || display == DisplayType::TableColumn {
            layout_box.content_rect = Rect::new(0.0, 0.0, 0.0, 0.0);
            return;
        }

        match layout_box.box_type {
            BoxType::BlockNode(_) => {
                self.layout_block(layout_box, containing_block);
            }
            BoxType::InlineNode(_) => {
                self.layout_inline(layout_box, containing_block);
            }
            BoxType::AnonymousBlock { .. } => {
                self.layout_anonymous(layout_box, containing_block);
            }
        }
    }

    fn layout_absolute(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let box_sizing = self.get_box_sizing(&layout_box.style);
        let position = &layout_box.dimensions.position;
        
        let has_left = position.left.is_some();
        let has_right = position.right.is_some();
        let has_top = position.top.is_some();
        let has_bottom = position.bottom.is_some();
        let has_explicit_width = layout_box.dimensions.width != 0.0;
        let has_explicit_height = layout_box.dimensions.height != 0.0;
        
        let mut content_width = if has_explicit_width {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else if has_left && has_right {
            let left = position.left.unwrap_or(0.0);
            let right = position.right.unwrap_or(0.0);
            containing_block.width
                - left
                - right
                - layout_box.dimensions.margin.horizontal()
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        } else {
            containing_block.width
                - layout_box.dimensions.margin.horizontal()
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let mut content_height = if has_explicit_height {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.height
                    - layout_box.dimensions.padding.vertical()
                    - layout_box.dimensions.border.vertical()
            } else {
                layout_box.dimensions.height
            }
        } else if has_top && has_bottom {
            let top = position.top.unwrap_or(0.0);
            let bottom = position.bottom.unwrap_or(0.0);
            containing_block.height
                - top
                - bottom
                - layout_box.dimensions.margin.vertical()
                - layout_box.dimensions.padding.vertical()
                - layout_box.dimensions.border.vertical()
        } else {
            0.0
        };

        let (constrained_width, constrained_height) = self.apply_size_constraints(
            content_width,
            content_height,
            &layout_box.dimensions,
        );
        content_width = constrained_width;
        content_height = constrained_height;

        if content_height == 0.0 && !layout_box.children.is_empty() {
            let mut max_child_bottom = 0.0_f32;
            for child in &layout_box.children {
                if child.content_rect.height > 0.0 {
                    let child_bottom = child.content_rect.y + child.content_rect.height;
                    if child_bottom > max_child_bottom {
                        max_child_bottom = child_bottom;
                    }
                }
            }
            if max_child_bottom > 0.0 {
                content_height = max_child_bottom - layout_box.dimensions.padding.top - layout_box.dimensions.border.top;
            } else {
                let total_text_height: f32 = layout_box.children.iter()
                    .filter(|c| matches!(c.box_type, BoxType::AnonymousBlock { .. }))
                    .map(|c| c.content_rect.height)
                    .sum();
                if total_text_height > 0.0 {
                    content_height = total_text_height;
                }
            }
        }

        if let Some(aspect_ratio) = layout_box.dimensions.aspect_ratio {
            let has_explicit_width = layout_box.dimensions.width != 0.0;
            let has_explicit_height = layout_box.dimensions.height != 0.0;
            
            if has_explicit_width && !has_explicit_height {
                content_height = content_width / aspect_ratio;
            } else if has_explicit_height && !has_explicit_width {
                content_width = content_height * aspect_ratio;
            }
        }

        let outer_width = content_width
            + layout_box.dimensions.padding.horizontal()
            + layout_box.dimensions.border.horizontal();
        let outer_height = content_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        let mut x = containing_block.x + layout_box.dimensions.margin.left;
        let mut y = containing_block.y + layout_box.dimensions.margin.top;

        if let Some(left) = layout_box.dimensions.position.left {
            x = containing_block.x + left + layout_box.dimensions.margin.left;
        } else if let Some(right) = layout_box.dimensions.position.right {
            x = containing_block.x + containing_block.width - right - outer_width;
        }

        if let Some(top) = layout_box.dimensions.position.top {
            y = containing_block.y + top + layout_box.dimensions.margin.top;
        } else if let Some(bottom) = layout_box.dimensions.position.bottom {
            y = containing_block.y + containing_block.height - bottom - outer_height;
        }

        let child_containing_block = Rect::new(
            x + layout_box.dimensions.padding.left + layout_box.dimensions.border.left,
            y + layout_box.dimensions.padding.top + layout_box.dimensions.border.top,
            content_width,
            content_height,
        );

        for child in &mut layout_box.children {
            if Self::is_text_only(child) {
                continue;
            }
            self.layout_box(child, &child_containing_block);
        }

        if !has_explicit_height && !(has_top && has_bottom) {
            let mut max_child_bottom = 0.0_f32;
            for child in &layout_box.children {
                let child_bottom = child.content_rect.y + child.content_rect.height - y;
                if child_bottom > max_child_bottom {
                    max_child_bottom = child_bottom;
                }
            }
            if max_child_bottom > 0.0 {
                content_height = max_child_bottom;
            }
        }

        let outer_width = content_width
            + layout_box.dimensions.padding.horizontal()
            + layout_box.dimensions.border.horizontal();
        let outer_height = content_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        layout_box.content_rect = Rect::new(x, y, outer_width, outer_height);
    }

    fn layout_sticky(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        self.layout_block(layout_box, containing_block);
    }

    fn layout_block(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        if layout_box.dimensions.column_count.is_some() || layout_box.dimensions.column_width.is_some() {
            self.layout_columns(layout_box, containing_block);
            return;
        }
        
        let position_type = self.get_position_type(&layout_box.style);
        let box_sizing = self.get_box_sizing(&layout_box.style);
        
        let resolved_padding = self.resolve_edge_percentages(layout_box.dimensions.padding, containing_block.width);
        let resolved_margin = self.resolve_edge_percentages(layout_box.dimensions.margin, containing_block.width);
        
        let width_value = layout_box.style.get("width").map(|s| s.to_string());
        let height_value = layout_box.style.get("height").map(|s| s.to_string());
        
        let mut content_width = if let Some(ref w) = width_value {
            if w.trim().starts_with("calc(") {
                let calculated = self.parse_length_with_calc(w, containing_block.width);
                if box_sizing == BoxSizing::BorderBox {
                    calculated - resolved_padding.horizontal() - layout_box.dimensions.border.horizontal()
                } else {
                    calculated
                }
            } else if layout_box.dimensions.width != 0.0 {
                let width = if layout_box.dimensions.width < 0.0 {
                    let percent = -layout_box.dimensions.width;
                    percent / 100.0 * containing_block.width
                } else {
                    layout_box.dimensions.width
                };
                
                if box_sizing == BoxSizing::BorderBox {
                    width - resolved_padding.horizontal() - layout_box.dimensions.border.horizontal()
                } else {
                    width
                }
            } else {
                containing_block.width
                    - resolved_margin.horizontal()
                    - resolved_padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            }
        } else if layout_box.dimensions.width != 0.0 {
            let width = if layout_box.dimensions.width < 0.0 {
                let percent = -layout_box.dimensions.width;
                percent / 100.0 * containing_block.width
            } else {
                layout_box.dimensions.width
            };
            
            if box_sizing == BoxSizing::BorderBox {
                width - resolved_padding.horizontal() - layout_box.dimensions.border.horizontal()
            } else {
                width
            }
        } else {
            containing_block.width
                - resolved_margin.horizontal()
                - resolved_padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let margin_left = resolved_margin.left;
        let _margin_top = resolved_margin.top;
        let margin_right = resolved_margin.right;
        let _margin_bottom = resolved_margin.bottom;
        
        let padding_left = resolved_padding.left;
        let padding_right = resolved_padding.right;
        let padding_top = resolved_padding.top;
        let padding_bottom = resolved_padding.bottom;

        let content_start_x = containing_block.x + margin_left + padding_left + layout_box.dimensions.border.left;
        let start_y = containing_block.y;
        let mut y = start_y + padding_top + layout_box.dimensions.border.top;
        
        let parent_height = if layout_box.dimensions.height != 0.0 {
            if layout_box.dimensions.height < 0.0 {
                let percent = -layout_box.dimensions.height;
                percent / 100.0 * containing_block.height
            } else {
                layout_box.dimensions.height
            }
        } else {
            containing_block.height
        };
        
        let mut left_float_x = content_start_x;
        let mut left_float_max_y = y;
        let mut right_float_x = content_start_x + content_width;
        let mut right_float_max_y = y;
        
        let mut inline_x = content_start_x;
        let font_size = self.get_font_size(&layout_box.style);
        let default_line_height = self.get_line_height(&layout_box.style, font_size);
        let mut inline_line_height = default_line_height;
        let mut inline_line_y = y;
        
        struct InlineBlockLineInfo {
            indices: Vec<usize>,
            line_y: f32,
            line_height: f32,
            max_baseline: f32,
        }
        
        let mut inline_lines: Vec<InlineBlockLineInfo> = Vec::new();
        let mut current_line_indices: Vec<usize> = Vec::new();
        let mut current_line_max_baseline = 0.0_f32;

        for (child_idx, child) in layout_box.children.iter_mut().enumerate() {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_position = self.get_position_type(&child.style);
            if child_position == PositionType::Absolute || child_position == PositionType::Fixed {
                continue;
            }
            
            let child_display = self.get_display_type(&child.style);
            if child_display == DisplayType::None {
                continue;
            }
            
            let child_float = self.get_float(&child.style);
            let child_clear = self.get_clear(&child.style);
            
            match child_clear {
                ClearType::Left | ClearType::Both => {
                    if left_float_max_y > y {
                        y = left_float_max_y;
                    }
                }
                ClearType::Right => {
                    if right_float_max_y > y {
                        y = right_float_max_y;
                    }
                }
                ClearType::None => {}
            }
            
            match child_clear {
                ClearType::Right | ClearType::Both => {
                    if right_float_max_y > y {
                        y = right_float_max_y;
                    }
                }
                ClearType::Left => {}
                ClearType::None => {}
            }
            
            if child_display == DisplayType::InlineBlock && child_float == FloatType::None {
                let box_sizing = self.get_box_sizing(&child.style);
                let child_width = if child.dimensions.width > 0.0 {
                    if box_sizing == BoxSizing::BorderBox {
                        child.dimensions.width
                    } else {
                        child.dimensions.width
                            + child.dimensions.padding.horizontal()
                            + child.dimensions.border.horizontal()
                    }
                } else {
                    0.0
                };
                
                let child_height = if child.dimensions.height > 0.0 {
                    if box_sizing == BoxSizing::BorderBox {
                        child.dimensions.height
                    } else {
                        child.dimensions.height
                            + child.dimensions.padding.vertical()
                            + child.dimensions.border.vertical()
                    }
                } else {
                    0.0
                };
                
                let child_padding_top = self.resolve_percentage(child.dimensions.padding.top, containing_block.width);
                let child_margin_left = self.resolve_percentage(child.dimensions.margin.left, containing_block.width);
                let child_margin_right = self.resolve_percentage(child.dimensions.margin.right, containing_block.width);
                let child_margin_top = self.resolve_percentage(child.dimensions.margin.top, containing_block.width);
                let child_margin_bottom = self.resolve_percentage(child.dimensions.margin.bottom, containing_block.width);
                let child_margin_h = child_margin_left + child_margin_right;
                let child_margin_v = child_margin_top + child_margin_bottom;
                
                let vertical_align = self.get_vertical_align(&child.style);
                
                if inline_x + child_width + child_margin_h > content_start_x + content_width && inline_x > content_start_x {
                    if !current_line_indices.is_empty() {
                        inline_lines.push(InlineBlockLineInfo {
                            indices: current_line_indices.clone(),
                            line_y: inline_line_y,
                            line_height: inline_line_height,
                            max_baseline: current_line_max_baseline,
                        });
                        current_line_indices.clear();
                    }
                    
                    inline_x = content_start_x;
                    inline_line_y += inline_line_height;
                    y = inline_line_y;
                    inline_line_height = 0.0;
                    current_line_max_baseline = 0.0;
                }
                
                current_line_indices.push(child_idx);
                
                let baseline = if vertical_align == VerticalAlign::Baseline {
                    child_padding_top + 16.0
                } else {
                    0.0
                };
                current_line_max_baseline = current_line_max_baseline.max(baseline);
                
                child.content_rect.x = inline_x + child_margin_left;
                child.content_rect.y = inline_line_y + child_margin_top;
                child.content_rect.width = child_width;
                child.content_rect.height = child_height;
                
                inline_line_height = inline_line_height.max(child_height + child_margin_v);
                inline_x += child_width + child_margin_h;
                continue;
            }
            
            let child_containing_block = Rect::new(
                content_start_x,
                y,
                content_width,
                parent_height,
            );

            self.layout_box(child, &child_containing_block);
            
            match child_float {
                FloatType::Left => {
                    child.content_rect.x = left_float_x;
                    child.content_rect.y = y;
                    if left_float_max_y > y && left_float_x > content_start_x {
                        let available_width = right_float_x - left_float_x;
                        if child.content_rect.width > available_width {
                            y = left_float_max_y;
                            child.content_rect.y = y;
                            left_float_x = content_start_x;
                            child.content_rect.x = left_float_x;
                        }
                    }
                    left_float_x = child.content_rect.x + child.content_rect.width;
                    left_float_max_y = child.content_rect.y + child.content_rect.height;
                }
                FloatType::Right => {
                    let right_x = content_start_x + content_width - child.content_rect.width;
                    child.content_rect.x = right_x;
                    child.content_rect.y = y;
                    if right_float_max_y > y && right_float_x < content_start_x + content_width {
                        let available_width = right_float_x - left_float_x;
                        if child.content_rect.width > available_width {
                            y = right_float_max_y;
                            child.content_rect.y = y;
                            right_float_x = content_start_x + content_width;
                            let right_x = right_float_x - child.content_rect.width;
                            child.content_rect.x = right_x;
                        }
                    }
                    right_float_x = child.content_rect.x;
                    right_float_max_y = child.content_rect.y + child.content_rect.height;
                }
                FloatType::None => {
                    let child_display = self.get_display_type(&child.style);
                    if child_display != DisplayType::InlineBlock {
                        let child_height = if matches!(child.box_type, BoxType::AnonymousBlock { .. }) && child.content_rect.height > 0.0 {
                            let parent_font_size = self.get_font_size(&layout_box.style);
                            let parent_line_height = self.get_line_height(&layout_box.style, parent_font_size);
                            let tab_size = layout_box.dimensions.tab_size;
                            
                            let text_content = self.get_text_content(child);
                            if !text_content.is_empty() && content_width > 0.0 {
                                let (_, wrapped_height) = measure_text_wrapped_with_tab_size(
                                    &text_content,
                                    parent_font_size,
                                    content_width,
                                    parent_line_height,
                                    tab_size,
                                );
                                wrapped_height
                            } else {
                                parent_line_height.max(child.content_rect.height)
                            }
                        } else {
                            child.content_rect.height
                        };
                        child.content_rect.height = child_height;
                        
                        y += child_height
                            + child.dimensions.margin.vertical();
                    }
                }
            }
        }

        if !current_line_indices.is_empty() {
            inline_lines.push(InlineBlockLineInfo {
                indices: current_line_indices,
                line_y: inline_line_y,
                line_height: inline_line_height,
                max_baseline: current_line_max_baseline,
            });
        }

        for line_info in &inline_lines {
            for &idx in &line_info.indices {
                let child = &mut layout_box.children[idx];
                let child_display = self.get_display_type(&child.style);
                if child_display != DisplayType::InlineBlock {
                    continue;
                }
                
                let vertical_align = self.get_vertical_align(&child.style);
                let child_height = child.content_rect.height;
                let line_height = line_info.line_height;
                let line_y = line_info.line_y;
                let max_baseline = line_info.max_baseline;
                
                let font_size = self.get_font_size(&layout_box.style);
                let text_height = font_size;
                let text_top_offset = (line_height - text_height) / 2.0;
                let text_bottom_offset = text_top_offset + text_height;
                
                match vertical_align {
                    VerticalAlign::Baseline => {
                        let child_padding_top = self.resolve_percentage(child.dimensions.padding.top, containing_block.width);
                        let child_baseline = child_padding_top + 16.0;
                        let baseline_diff = max_baseline - child_baseline;
                        child.content_rect.y += baseline_diff;
                    }
                    VerticalAlign::Top => {
                        child.content_rect.y = line_y;
                    }
                    VerticalAlign::Middle => {
                        let offset = (line_height - child_height) / 2.0;
                        child.content_rect.y = line_y + offset;
                    }
                    VerticalAlign::Bottom => {
                        child.content_rect.y = line_y + line_height - child_height;
                    }
                    VerticalAlign::TextTop => {
                        child.content_rect.y = line_y + text_top_offset;
                    }
                    VerticalAlign::TextBottom => {
                        child.content_rect.y = line_y + text_bottom_offset - child_height;
                    }
                    _ => {}
                }
            }
        }

        let inline_block_final_height = if inline_line_height > 0.0 {
            inline_line_y + inline_line_height - start_y - padding_top - layout_box.dimensions.border.top
        } else {
            0.0
        };

        let has_contain_size = layout_box.dimensions.contain == Contain::Size 
            || layout_box.dimensions.contain == Contain::Strict;

        let mut content_height = if let Some(ref h) = height_value {
            if h.trim().starts_with("calc(") {
                let calculated = self.parse_length_with_calc(h, containing_block.height);
                if box_sizing == BoxSizing::BorderBox {
                    calculated - padding_top - padding_bottom - layout_box.dimensions.border.vertical()
                } else {
                    calculated
                }
            } else if layout_box.dimensions.height != 0.0 {
                let height = if layout_box.dimensions.height < 0.0 {
                    let percent = -layout_box.dimensions.height;
                    percent / 100.0 * containing_block.height
                } else {
                    layout_box.dimensions.height
                };
                
                if box_sizing == BoxSizing::BorderBox {
                    height - padding_top - padding_bottom - layout_box.dimensions.border.vertical()
                } else {
                    height
                }
            } else if has_contain_size {
                0.0
            } else {
                let children_height = y - start_y;
                let float_height = left_float_max_y.max(right_float_max_y) - start_y;
                let inline_height = inline_block_final_height;
                let max_height = children_height.max(float_height).max(inline_height);
                if max_height > 0.0 { max_height } else { 0.0 }
            }
        } else if layout_box.dimensions.height != 0.0 {
            let height = if layout_box.dimensions.height < 0.0 {
                let percent = -layout_box.dimensions.height;
                percent / 100.0 * containing_block.height
            } else {
                layout_box.dimensions.height
            };
            
            if box_sizing == BoxSizing::BorderBox {
                height - padding_top - padding_bottom - layout_box.dimensions.border.vertical()
            } else {
                height
            }
        } else if has_contain_size {
            0.0
        } else {
            let children_height = y - start_y - padding_top - layout_box.dimensions.border.top;
            let float_height = left_float_max_y.max(right_float_max_y) - start_y - padding_top - layout_box.dimensions.border.top;
            let inline_height = inline_block_final_height;
            let max_height = children_height.max(float_height).max(inline_height);
            
            if max_height > 0.0 { max_height } else { 0.0 }
        };
        
        let (constrained_width, constrained_height) = self.apply_size_constraints(
            content_width,
            content_height,
            &layout_box.dimensions,
        );
        content_width = constrained_width;
        content_height = constrained_height;

        if let Some(aspect_ratio) = layout_box.dimensions.aspect_ratio {
            let has_explicit_width = width_value.is_some();
            let has_explicit_height = height_value.is_some();
            
            if has_explicit_width && !has_explicit_height {
                content_height = content_width / aspect_ratio;
            } else if has_explicit_height && !has_explicit_width {
                content_width = content_height * aspect_ratio;
            }
        }

        let outer_width = content_width
            + padding_left
            + padding_right
            + layout_box.dimensions.border.horizontal();
        let outer_height = content_height
            + padding_top
            + padding_bottom
            + layout_box.dimensions.border.vertical();

        let available_width = containing_block.width - outer_width;
        let (final_margin_left, _final_margin_right) = if layout_box.dimensions.margin.left_auto && layout_box.dimensions.margin.right_auto {
            (available_width / 2.0, available_width / 2.0)
        } else if layout_box.dimensions.margin.left_auto {
            (available_width - margin_right, margin_right)
        } else if layout_box.dimensions.margin.right_auto {
            (margin_left, available_width - margin_left)
        } else {
            (margin_left, margin_right)
        };

        let mut x = containing_block.x + final_margin_left;
        let mut final_y = start_y;

        if position_type == PositionType::Relative {
            if let Some(left) = layout_box.dimensions.position.left {
                x += left;
            } else if let Some(right) = layout_box.dimensions.position.right {
                x -= right;
            }
            if let Some(top) = layout_box.dimensions.position.top {
                final_y += top;
            } else if let Some(bottom) = layout_box.dimensions.position.bottom {
                final_y -= bottom;
            }
        }

        layout_box.content_rect = Rect::new(
            x,
            final_y,
            outer_width,
            outer_height,
        );
    }

    fn layout_inline(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let font_size = self.get_font_size(&layout_box.style);
        let line_height_value = self.get_line_height(&layout_box.style, font_size);
        let mut x = containing_block.x;
        let mut y = containing_block.y;
        let mut line_height = 0.0_f32;
        let mut max_width = 0.0_f32;

        for child in &mut layout_box.children {
            let child_display = self.get_display_type(&child.style);
            
            if child_display == DisplayType::InlineBlock {
                let box_sizing = self.get_box_sizing(&child.style);
                let child_width = if child.dimensions.width > 0.0 {
                    if box_sizing == BoxSizing::BorderBox {
                        child.dimensions.width
                    } else {
                        child.dimensions.width
                            + child.dimensions.padding.horizontal()
                            + child.dimensions.border.horizontal()
                    }
                } else {
                    0.0
                };
                
                let child_height = if child.dimensions.height > 0.0 {
                    if box_sizing == BoxSizing::BorderBox {
                        child.dimensions.height
                    } else {
                        child.dimensions.height
                            + child.dimensions.padding.vertical()
                            + child.dimensions.border.vertical()
                    }
                } else {
                    line_height_value
                };
                
                if x + child_width > containing_block.x + containing_block.width && x > containing_block.x {
                    x = containing_block.x;
                    y += line_height;
                    line_height = 0.0;
                }
                
                child.content_rect.x = x;
                child.content_rect.y = y;
                child.content_rect.width = child_width;
                child.content_rect.height = child_height;
                
                line_height = line_height.max(child_height);
                x += child_width + child.dimensions.margin.horizontal();
                max_width = max_width.max(x - containing_block.x);
            } else {
                let child_containing_block = Rect::new(x, y, containing_block.width, containing_block.height);
                self.layout_box(child, &child_containing_block);

                if x + child.content_rect.width > containing_block.x + containing_block.width {
                    x = containing_block.x;
                    y += line_height;
                    line_height = 0.0;
                }

                child.content_rect.x = x;
                child.content_rect.y = y;

                line_height = line_height.max(child.content_rect.height).max(line_height_value);
                x += child.content_rect.width;
                max_width = max_width.max(x - containing_block.x);
            }
        }

        let final_width = if max_width > 0.0 { max_width } else { 0.0 };
        let final_height = if line_height > 0.0 { line_height } else { line_height_value };

        layout_box.content_rect = Rect::new(
            containing_block.x,
            containing_block.y,
            final_width,
            final_height,
        );
    }

    fn calculate_baseline(&self, layout_box: &LayoutBox) -> f32 {
        let text = self.get_text_content(layout_box);
        if !text.is_empty() {
            let font_size = self.get_font_size(&layout_box.style);
            let metrics = crate::text_metrics::measure_text(&text, font_size);
            metrics.ascent.abs()
        } else {
            layout_box.content_rect.height * 0.8
        }
    }

    fn layout_flex(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let flex_direction = self.get_flex_direction(&layout_box.style);
        let flex_wrap = self.get_flex_wrap(&layout_box.style);
        let justify_content = self.get_justify_content(&layout_box.style);
        let align_items = self.get_align_items(&layout_box.style);
        let align_content = self.get_align_content(&layout_box.style);
        let box_sizing = self.get_box_sizing(&layout_box.style);
        let (row_gap, column_gap) = self.get_gap(&layout_box.style);

        let is_row = matches!(flex_direction, FlexDirection::Row | FlexDirection::RowReverse);
        let is_reverse = matches!(flex_direction, FlexDirection::RowReverse | FlexDirection::ColumnReverse);
        let is_wrap = matches!(flex_wrap, FlexWrap::Wrap | FlexWrap::WrapReverse);
        let is_wrap_reverse = matches!(flex_wrap, FlexWrap::WrapReverse);
        
        let main_gap = if is_row { column_gap } else { row_gap };
        let cross_gap = if is_row { row_gap } else { column_gap };

        let container_width = if layout_box.dimensions.width > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else {
            containing_block.width
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };
        let container_height = if layout_box.dimensions.height > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.height
                    - layout_box.dimensions.padding.vertical()
                    - layout_box.dimensions.border.vertical()
            } else {
                layout_box.dimensions.height
            }
        } else {
            0.0
        };

        let content_start_x = containing_block.x
            + layout_box.dimensions.padding.left
            + layout_box.dimensions.border.left;
        let content_start_y = containing_block.y
            + layout_box.dimensions.padding.top
            + layout_box.dimensions.border.top;

        let container_main_size = if is_row { container_width } else { container_height };

        let non_text_children: Vec<usize> = layout_box.children.iter()
            .enumerate()
            .filter(|(_, c)| {
                if Self::is_text_only(c) {
                    return false;
                }
                let child_position = self.get_position_type(&c.style);
                child_position != PositionType::Absolute && child_position != PositionType::Fixed
            })
            .map(|(i, _)| i)
            .collect();

        let mut all_items: Vec<FlexItem> = Vec::new();
        for &i in &non_text_children {
            let child = &layout_box.children[i];
            let (main_size, cross_size, main_margin, cross_margin_before, cross_margin_after) = if is_row {
                let flex_basis = self.get_flex_basis(&child.style, is_row);
                let w = if let Some(fb) = flex_basis {
                    fb
                } else if child.dimensions.width > 0.0 {
                    child.dimensions.width
                } else {
                    child.content_rect.width
                };
                let h = if child.dimensions.height > 0.0 {
                    child.dimensions.height
                } else {
                    child.content_rect.height
                };
                let (cw, ch) = self.apply_size_constraints(w, h, &child.dimensions);
                (cw, ch, child.dimensions.margin.horizontal(), child.dimensions.margin.top, child.dimensions.margin.bottom)
            } else {
                let flex_basis = self.get_flex_basis(&child.style, is_row);
                let w = if child.dimensions.width > 0.0 {
                    child.dimensions.width
                } else {
                    child.content_rect.width
                };
                let h = if let Some(fb) = flex_basis {
                    fb
                } else if child.dimensions.height > 0.0 {
                    child.dimensions.height
                } else {
                    child.content_rect.height
                };
                let (cw, ch) = self.apply_size_constraints(w, h, &child.dimensions);
                let mm = child.dimensions.margin.vertical();
                (ch, cw, mm, child.dimensions.margin.left, child.dimensions.margin.right)
            };
            let flex_grow = self.get_flex_grow(&child.style);
            let flex_shrink = self.get_flex_shrink(&child.style);
            let order = self.get_order(&child.style);
            let align_self = self.get_align_self(&child.style);
            let base_size = main_size;
            all_items.push(FlexItem {
                child_idx: i,
                main_size,
                cross_size,
                main_margin,
                cross_margin_before,
                cross_margin_after,
                flex_grow,
                flex_shrink,
                base_size,
                order,
                align_self,
            });
        }

        all_items.sort_by_key(|item| item.order);

        if all_items.is_empty() {
            let outer_width = container_width
                + layout_box.dimensions.padding.horizontal()
                + layout_box.dimensions.border.horizontal();
            let outer_height = container_height
                + layout_box.dimensions.padding.vertical()
                + layout_box.dimensions.border.vertical();
            layout_box.content_rect = Rect::new(
                containing_block.x,
                containing_block.y,
                outer_width,
                outer_height,
            );
            return;
        }

        let mut lines: Vec<Vec<usize>> = Vec::new();
        if is_wrap {
            let mut current_line: Vec<usize> = Vec::new();
            let mut current_line_size = 0.0_f32;
            
            for (i, item) in all_items.iter().enumerate() {
                let item_total_size = item.main_size + item.main_margin;
                let gap_to_add = if current_line.is_empty() { 0.0 } else { main_gap };
                if !current_line.is_empty() && current_line_size + gap_to_add + item_total_size > container_main_size {
                    lines.push(current_line);
                    current_line = Vec::new();
                    current_line_size = 0.0;
                }
                current_line.push(i);
                current_line_size += gap_to_add + item_total_size;
            }
            if !current_line.is_empty() {
                lines.push(current_line);
            }
        } else {
            lines.push((0..all_items.len()).collect());
        }

        if is_wrap_reverse {
            lines.reverse();
        }

        let mut max_cross_in_lines: Vec<f32> = Vec::new();
        for line in &lines {
            let max_cross = line.iter()
                .map(|&i| all_items[i].cross_size + all_items[i].cross_margin_before + all_items[i].cross_margin_after)
                .fold(0.0_f32, f32::max);
            max_cross_in_lines.push(max_cross);
        }

        let total_cross_gap = if lines.len() > 1 { cross_gap * (lines.len() - 1) as f32 } else { 0.0 };
        let total_cross_size: f32 = max_cross_in_lines.iter().sum::<f32>() + total_cross_gap;
        let cross_free_space = if is_row { container_height } else { container_width } - total_cross_size;
        
        let num_lines = lines.len();
        let initial_offset = match align_content {
            AlignContent::FlexStart => 0.0,
            AlignContent::FlexEnd => cross_free_space,
            AlignContent::Center => cross_free_space / 2.0,
            AlignContent::SpaceBetween if num_lines > 1 => 0.0,
            AlignContent::SpaceAround if num_lines > 0 => cross_free_space / (num_lines as f32 * 2.0),
            AlignContent::Stretch => 0.0,
            _ => 0.0,
        };
        
        let line_gap = match align_content {
            AlignContent::SpaceBetween if num_lines > 1 => cross_free_space / ((num_lines - 1) as f32),
            AlignContent::SpaceAround if num_lines > 0 => cross_free_space / (num_lines as f32),
            _ => 0.0,
        };
        
        let mut current_cross_offset = if is_wrap_reverse {
            cross_free_space - initial_offset
        } else {
            initial_offset
        };

        for (line_idx, line) in lines.iter().enumerate() {
            let line_total_base: f32 = line.iter()
                .map(|&i| all_items[i].base_size + all_items[i].main_margin)
                .sum();
            let _line_free_space = container_main_size - line_total_base;
            
            let _total_grow: f32 = line.iter().map(|&i| all_items[i].flex_grow).sum();
            let _total_shrink: f32 = line.iter()
                .map(|&i| all_items[i].flex_shrink * all_items[i].base_size)
                .sum();
            
            let line_max_cross = max_cross_in_lines[line_idx];
            
            for _ in 0..3 {
                let line_total_main: f32 = line.iter()
                    .map(|&i| all_items[i].main_size + all_items[i].main_margin)
                    .sum();
                let line_free_space_current = container_main_size - line_total_main;
                
                if line_free_space_current.abs() < 0.01 {
                    break;
                }
                
                if line_free_space_current > 0.0 {
                    let mut constrained_items = Vec::new();
                    let mut unconstrained_grow_sum = 0.0_f32;
                    
                    for &i in line {
                        let child = &layout_box.children[all_items[i].child_idx];
                        let max_size = if is_row {
                            child.dimensions.max_width
                        } else {
                            child.dimensions.max_height
                        };
                        
                        if let Some(max_w) = max_size {
                            if all_items[i].main_size >= max_w {
                                constrained_items.push(i);
                            } else {
                                unconstrained_grow_sum += all_items[i].flex_grow;
                            }
                        } else {
                            unconstrained_grow_sum += all_items[i].flex_grow;
                        }
                    }
                    
                    if unconstrained_grow_sum > 0.0 {
                        for &i in line {
                            if constrained_items.contains(&i) {
                                continue;
                            }
                            
                            let child = &layout_box.children[all_items[i].child_idx];
                            let max_size = if is_row {
                                child.dimensions.max_width
                            } else {
                                child.dimensions.max_height
                            };
                            
                            let extra = (line_free_space_current * all_items[i].flex_grow) / unconstrained_grow_sum;
                            let new_size = all_items[i].main_size + extra;
                            
                            if let Some(max_w) = max_size {
                                all_items[i].main_size = new_size.min(max_w);
                            } else {
                                all_items[i].main_size = new_size;
                            }
                        }
                    }
                } else if line_free_space_current < 0.0 {
                    let mut constrained_items = Vec::new();
                    let mut unconstrained_shrink_sum = 0.0_f32;
                    
                    for &i in line {
                        let child = &layout_box.children[all_items[i].child_idx];
                        let min_size = if is_row {
                            child.dimensions.min_width
                        } else {
                            child.dimensions.min_height
                        };
                        
                        if let Some(min_w) = min_size {
                            if all_items[i].main_size <= min_w {
                                constrained_items.push(i);
                            } else {
                                unconstrained_shrink_sum += all_items[i].flex_shrink * all_items[i].base_size;
                            }
                        } else {
                            unconstrained_shrink_sum += all_items[i].flex_shrink * all_items[i].base_size;
                        }
                    }
                    
                    if unconstrained_shrink_sum > 0.0 {
                        for &i in line {
                            if constrained_items.contains(&i) {
                                continue;
                            }
                            
                            let child = &layout_box.children[all_items[i].child_idx];
                            let min_size = if is_row {
                                child.dimensions.min_width
                            } else {
                                child.dimensions.min_height
                            };
                            
                            let shrink_factor = (all_items[i].flex_shrink * all_items[i].base_size) / unconstrained_shrink_sum;
                            let shrink_amount = (-line_free_space_current) * shrink_factor;
                            let new_size = (all_items[i].main_size - shrink_amount).max(0.0);
                            
                            if let Some(min_w) = min_size {
                                all_items[i].main_size = new_size.max(min_w);
                            } else {
                                all_items[i].main_size = new_size;
                            }
                        }
                    }
                }
            }
            
            let line_total_main: f32 = line.iter()
                .map(|&i| all_items[i].main_size + all_items[i].main_margin)
                .sum();
            let line_free_space_after = container_main_size - line_total_main;
            let container_cross_size = if is_row { container_height } else { container_width };

            let line_items: Vec<&FlexItem> = line.iter().map(|&i| &all_items[i]).collect();
            let (main_offsets, _cross_offset_in_line) = Self::calculate_flex_positions_for_line(
                &line_items,
                line_free_space_after,
                line_max_cross,
                container_cross_size,
                justify_content,
                align_items,
                is_row,
                is_reverse,
                main_gap,
            );

            let mut baseline_offsets: Vec<f32> = Vec::with_capacity(line.len());
            let mut max_baseline: f32 = 0.0;

            for (item_idx, &i) in line.iter().enumerate() {
                let item = &all_items[i];
                let child = &mut layout_box.children[item.child_idx];
                
                let item_align = item.align_self.unwrap_or(align_items);
                
                let child_x = if is_row {
                    content_start_x + main_offsets[item_idx] + child.dimensions.margin.left
                } else {
                    content_start_x + current_cross_offset + item.cross_margin_before
                };
                let child_y = if is_row {
                    content_start_y + current_cross_offset + item.cross_margin_before
                } else {
                    content_start_y + main_offsets[item_idx] + child.dimensions.margin.top
                };

                let child_containing_block = Rect::new(
                    child_x,
                    child_y,
                    container_width,
                    container_height,
                );
                self.layout_box(child, &child_containing_block);
                
                child.content_rect.x = child_x;
                child.content_rect.y = child_y;
                
                if is_row {
                    child.content_rect.width = item.main_size;
                } else {
                    child.content_rect.height = item.main_size;
                }

                let baseline = if matches!(item_align, AlignItems::Baseline) && is_row {
                    self.calculate_baseline(child)
                } else {
                    0.0
                };
                baseline_offsets.push(baseline);
                max_baseline = max_baseline.max(baseline);
            }

            for (item_idx, &i) in line.iter().enumerate() {
                let item = &all_items[i];
                let child = &mut layout_box.children[item.child_idx];
                
                let item_align = item.align_self.unwrap_or(align_items);
                let cross_offset_for_item = match item_align {
                    AlignItems::FlexStart => 0.0,
                    AlignItems::FlexEnd => container_cross_size - item.cross_size,
                    AlignItems::Center => (container_cross_size - item.cross_size) / 2.0,
                    AlignItems::Stretch => 0.0,
                    AlignItems::Baseline => {
                        if is_row {
                            max_baseline - baseline_offsets[item_idx]
                        } else {
                            0.0
                        }
                    }
                };

                if matches!(item_align, AlignItems::Baseline) || matches!(item_align, AlignItems::Stretch) {
                    if is_row {
                        child.content_rect.y += cross_offset_for_item;
                    } else {
                        child.content_rect.x += cross_offset_for_item;
                    }
                } else {
                    if is_row {
                        child.content_rect.y += cross_offset_for_item;
                    } else {
                        child.content_rect.x += cross_offset_for_item;
                    }
                }
                
                let child_position = self.get_position_type(&child.style);
                if child_position == PositionType::Relative {
                    if let Some(top) = child.dimensions.position.top {
                        child.content_rect.y += top;
                    } else if let Some(bottom) = child.dimensions.position.bottom {
                        child.content_rect.y -= bottom;
                    }
                    if let Some(left) = child.dimensions.position.left {
                        child.content_rect.x += left;
                    } else if let Some(right) = child.dimensions.position.right {
                        child.content_rect.x -= right;
                    }
                }
                
                if matches!(item_align, AlignItems::Stretch) {
                    if is_row && child.dimensions.height == 0.0 {
                        child.content_rect.height = container_cross_size - child.dimensions.margin.vertical();
                    } else if !is_row && child.dimensions.width == 0.0 {
                        child.content_rect.width = container_cross_size - child.dimensions.margin.horizontal();
                    }
                }
            }

            if is_wrap_reverse {
                current_cross_offset -= line_max_cross + cross_gap + line_gap;
            } else {
                current_cross_offset += line_max_cross + cross_gap + line_gap;
            }
        }

        let actual_container_height = if layout_box.dimensions.height > 0.0 {
            container_height
        } else {
            let mut max_y = 0.0_f32;
            for child in &layout_box.children {
                if Self::is_text_only(child) {
                    continue;
                }
                let child_bottom = child.content_rect.y - containing_block.y + child.content_rect.height;
                max_y = max_y.max(child_bottom);
            }
            max_y
        };

        let outer_width = container_width
            + layout_box.dimensions.padding.horizontal()
            + layout_box.dimensions.border.horizontal();
        let outer_height = actual_container_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        layout_box.content_rect = Rect::new(
            containing_block.x,
            containing_block.y,
            outer_width,
            outer_height,
        );
    }

    fn calculate_flex_positions_for_line(
        items: &[&FlexItem],
        free_space: f32,
        _line_cross_size: f32,
        container_cross_size: f32,
        justify_content: JustifyContent,
        align_items: AlignItems,
        _is_row: bool,
        is_reverse: bool,
        main_gap: f32,
    ) -> (Vec<f32>, f32) {
        let n = items.len();
        let mut main_offsets = Vec::with_capacity(n);
        
        let total_gap = if n > 1 { main_gap * (n - 1) as f32 } else { 0.0 };
        let available_space = free_space - total_gap;

        let start_offset = match justify_content {
            JustifyContent::FlexStart => 0.0,
            JustifyContent::FlexEnd => available_space,
            JustifyContent::Center => available_space / 2.0,
            JustifyContent::SpaceBetween if n > 1 => 0.0,
            JustifyContent::SpaceAround if n > 0 => available_space / (n as f32 * 2.0),
            JustifyContent::SpaceEvenly if n > 0 => available_space / ((n + 1) as f32),
            _ => 0.0,
        };

        let gap = match justify_content {
            JustifyContent::SpaceBetween if n > 1 => available_space / ((n - 1) as f32),
            JustifyContent::SpaceAround if n > 0 => available_space / (n as f32),
            JustifyContent::SpaceEvenly if n > 0 => available_space / ((n + 1) as f32),
            _ => 0.0,
        };

        let mut current_offset = start_offset;
        for (i, item) in items.iter().enumerate() {
            main_offsets.push(current_offset);
            
            let item_gap = if i < n - 1 { main_gap } else { 0.0 };
            current_offset += item.main_size + item.main_margin + gap + item_gap;
        }

        if is_reverse {
            let total_main: f32 = items.iter().map(|item| item.main_size + item.main_margin).sum();
            let old_offsets = main_offsets.clone();
            for (i, offset) in main_offsets.iter_mut().enumerate() {
                *offset = total_main - old_offsets[i] - items[i].main_size - items[i].main_margin;
            }
        }

        let max_cross_size = items.iter().map(|item| item.cross_size).fold(0.0_f32, f32::max);
        let cross_offset = match align_items {
            AlignItems::FlexStart => 0.0,
            AlignItems::FlexEnd => container_cross_size - max_cross_size,
            AlignItems::Center => (container_cross_size - max_cross_size) / 2.0,
            AlignItems::Stretch | AlignItems::Baseline => 0.0,
        };

        (main_offsets, cross_offset)
    }

    fn get_flex_direction(&self, style: &ComputedStyle) -> FlexDirection {
        match style.get("flex-direction") {
            Some(value) => match value.as_str() {
                "row" => FlexDirection::Row,
                "row-reverse" => FlexDirection::RowReverse,
                "column" => FlexDirection::Column,
                "column-reverse" => FlexDirection::ColumnReverse,
                _ => FlexDirection::Row,
            },
            None => FlexDirection::Row,
        }
    }

    fn get_flex_wrap(&self, style: &ComputedStyle) -> FlexWrap {
        match style.get("flex-wrap") {
            Some(value) => match value.as_str() {
                "nowrap" => FlexWrap::Nowrap,
                "wrap" => FlexWrap::Wrap,
                "wrap-reverse" => FlexWrap::WrapReverse,
                _ => FlexWrap::Nowrap,
            },
            None => FlexWrap::Nowrap,
        }
    }

    fn get_flex_grow(&self, style: &ComputedStyle) -> f32 {
        match style.get("flex-grow") {
            Some(value) => value.parse().unwrap_or(0.0),
            None => 0.0,
        }
    }

    fn get_flex_shrink(&self, style: &ComputedStyle) -> f32 {
        match style.get("flex-shrink") {
            Some(value) => value.parse().unwrap_or(1.0),
            None => 1.0,
        }
    }

    fn get_flex_basis(&self, style: &ComputedStyle, _is_row: bool) -> Option<f32> {
        match style.get("flex-basis") {
            Some(value) => {
                let trimmed = value.trim();
                if trimmed == "auto" {
                    None
                } else if trimmed == "content" {
                    None
                } else if trimmed.ends_with('%') {
                    None
                } else {
                    Some(self.parse_length(trimmed))
                }
            }
            None => None,
        }
    }

    fn get_order(&self, style: &ComputedStyle) -> i32 {
        match style.get("order") {
            Some(value) => value.parse().unwrap_or(0),
            None => 0,
        }
    }

    fn get_gap(&self, style: &ComputedStyle) -> (f32, f32) {
        let row_gap = match style.get("row-gap") {
            Some(value) => self.parse_length(value),
            None => 0.0,
        };
        let column_gap = match style.get("column-gap") {
            Some(value) => self.parse_length(value),
            None => 0.0,
        };
        
        if let Some(value) = style.get("gap") {
            let parts: Vec<&str> = value.split_whitespace().collect();
            match parts.len() {
                1 => {
                    let v = self.parse_length(parts[0]);
                    return (v, v);
                }
                2 => {
                    return (self.parse_length(parts[0]), self.parse_length(parts[1]));
                }
                _ => {}
            }
        }
        
        (row_gap, column_gap)
    }

    fn get_justify_content(&self, style: &ComputedStyle) -> JustifyContent {
        match style.get("justify-content") {
            Some(value) => match value.as_str() {
                "flex-start" => JustifyContent::FlexStart,
                "flex-end" => JustifyContent::FlexEnd,
                "center" => JustifyContent::Center,
                "space-between" => JustifyContent::SpaceBetween,
                "space-around" => JustifyContent::SpaceAround,
                "space-evenly" => JustifyContent::SpaceEvenly,
                _ => JustifyContent::FlexStart,
            },
            None => JustifyContent::FlexStart,
        }
    }

    fn get_align_items(&self, style: &ComputedStyle) -> AlignItems {
        match style.get("align-items") {
            Some(value) => match value.as_str() {
                "flex-start" => AlignItems::FlexStart,
                "flex-end" => AlignItems::FlexEnd,
                "center" => AlignItems::Center,
                "stretch" => AlignItems::Stretch,
                "baseline" => AlignItems::Baseline,
                _ => AlignItems::Stretch,
            },
            None => AlignItems::Stretch,
        }
    }

    fn get_align_self(&self, style: &ComputedStyle) -> Option<AlignItems> {
        match style.get("align-self") {
            Some(value) => match value.as_str() {
                "auto" => None,
                "flex-start" => Some(AlignItems::FlexStart),
                "flex-end" => Some(AlignItems::FlexEnd),
                "center" => Some(AlignItems::Center),
                "stretch" => Some(AlignItems::Stretch),
                "baseline" => Some(AlignItems::Baseline),
                _ => None,
            },
            None => None,
        }
    }

    fn get_align_content(&self, style: &ComputedStyle) -> AlignContent {
        match style.get("align-content") {
            Some(value) => match value.as_str() {
                "flex-start" => AlignContent::FlexStart,
                "flex-end" => AlignContent::FlexEnd,
                "center" => AlignContent::Center,
                "space-between" => AlignContent::SpaceBetween,
                "space-around" => AlignContent::SpaceAround,
                "stretch" => AlignContent::Stretch,
                _ => AlignContent::Stretch,
            },
            None => AlignContent::Stretch,
        }
    }

    fn get_overflow(&self, style: &ComputedStyle) -> Overflow {
        match style.get("overflow") {
            Some(value) => match value.as_str() {
                "visible" => Overflow::Visible,
                "hidden" => Overflow::Hidden,
                "scroll" => Overflow::Scroll,
                "auto" => Overflow::Auto,
                _ => Overflow::Visible,
            },
            None => Overflow::Visible,
        }
    }

    fn get_vertical_align(&self, style: &ComputedStyle) -> VerticalAlign {
        match style.get("vertical-align") {
            Some(value) => match value.as_str() {
                "baseline" => VerticalAlign::Baseline,
                "top" => VerticalAlign::Top,
                "middle" => VerticalAlign::Middle,
                "bottom" => VerticalAlign::Bottom,
                "text-top" => VerticalAlign::TextTop,
                "text-bottom" => VerticalAlign::TextBottom,
                "sub" => VerticalAlign::Sub,
                "super" => VerticalAlign::Super,
                _ => VerticalAlign::Baseline,
            },
            None => VerticalAlign::Baseline,
        }
    }

    fn get_float(&self, style: &ComputedStyle) -> FloatType {
        match style.get("float") {
            Some(value) => match value.as_str() {
                "left" => FloatType::Left,
                "right" => FloatType::Right,
                "none" => FloatType::None,
                _ => FloatType::None,
            },
            None => FloatType::None,
        }
    }

    fn get_clear(&self, style: &ComputedStyle) -> ClearType {
        match style.get("clear") {
            Some(value) => match value.as_str() {
                "left" => ClearType::Left,
                "right" => ClearType::Right,
                "both" => ClearType::Both,
                "none" => ClearType::None,
                _ => ClearType::None,
            },
            None => ClearType::None,
        }
    }

    fn parse_grid_template(&self, value: &str) -> Vec<GridTrackSize> {
        let mut tracks = Vec::new();
        for part in value.split_whitespace() {
            if part.ends_with("fr") {
                let fr_value: f32 = part.trim_end_matches("fr").parse().unwrap_or(1.0);
                tracks.push(GridTrackSize::Fr(fr_value));
            } else if part.ends_with("px") {
                let px_value: f32 = part.trim_end_matches("px").parse().unwrap_or(0.0);
                tracks.push(GridTrackSize::Fixed(px_value));
            } else if part == "auto" {
                tracks.push(GridTrackSize::Auto);
            } else if part == "min-content" {
                tracks.push(GridTrackSize::MinContent);
            } else if part == "max-content" {
                tracks.push(GridTrackSize::MaxContent);
            } else if let Ok(num) = part.parse::<f32>() {
                tracks.push(GridTrackSize::Fixed(num));
            }
        }
        tracks
    }

    fn get_grid_template_columns(&self, style: &ComputedStyle) -> Vec<GridTrackSize> {
        match style.get("grid-template-columns") {
            Some(value) => self.parse_grid_template(value),
            None => Vec::new(),
        }
    }

    fn get_grid_template_rows(&self, style: &ComputedStyle) -> Vec<GridTrackSize> {
        match style.get("grid-template-rows") {
            Some(value) => self.parse_grid_template(value),
            None => Vec::new(),
        }
    }

    fn get_grid_gap(&self, style: &ComputedStyle) -> (f32, f32) {
        let row_gap = match style.get("grid-row-gap") {
            Some(value) => self.parse_length(value),
            None => match style.get("grid-gap") {
                Some(gap) => {
                    let parts: Vec<&str> = gap.split_whitespace().collect();
                    if !parts.is_empty() {
                        self.parse_length(parts[0])
                    } else {
                        0.0
                    }
                }
                None => 0.0,
            },
        };

        let column_gap = match style.get("grid-column-gap") {
            Some(value) => self.parse_length(value),
            None => match style.get("grid-gap") {
                Some(gap) => {
                    let parts: Vec<&str> = gap.split_whitespace().collect();
                    if parts.len() >= 2 {
                        self.parse_length(parts[1])
                    } else if parts.len() == 1 {
                        self.parse_length(parts[0])
                    } else {
                        0.0
                    }
                }
                None => 0.0,
            },
        };

        (row_gap, column_gap)
    }

    fn get_grid_column(&self, style: &ComputedStyle) -> (usize, usize) {
        match style.get("grid-column") {
            Some(value) => {
                let parts: Vec<&str> = value.split('/').collect();
                if parts.len() >= 2 {
                    let start: usize = parts[0].trim().parse().unwrap_or(1);
                    let end: usize = parts[1].trim().parse().unwrap_or(start + 1);
                    (start.max(1) - 1, end.max(1) - 1)
                } else {
                    (0, 1)
                }
            }
            None => (0, 1),
        }
    }

    fn get_grid_row(&self, style: &ComputedStyle) -> (usize, usize) {
        match style.get("grid-row") {
            Some(value) => {
                let parts: Vec<&str> = value.split('/').collect();
                if parts.len() >= 2 {
                    let start: usize = parts[0].trim().parse().unwrap_or(1);
                    let end: usize = parts[1].trim().parse().unwrap_or(start + 1);
                    (start.max(1) - 1, end.max(1) - 1)
                } else {
                    (0, 1)
                }
            }
            None => (0, 1),
        }
    }

    fn get_grid_auto_flow(&self, style: &ComputedStyle) -> GridAutoFlow {
        match style.get("grid-auto-flow") {
            Some(value) => {
                let value = value.trim().to_lowercase();
                if value.contains("dense") {
                    if value.contains("column") {
                        GridAutoFlow::ColumnDense
                    } else {
                        GridAutoFlow::RowDense
                    }
                } else if value == "column" {
                    GridAutoFlow::Column
                } else {
                    GridAutoFlow::Row
                }
            }
            None => GridAutoFlow::Row,
        }
    }

    fn get_grid_template_areas(&self, style: &ComputedStyle) -> (Vec<Vec<String>>, Vec<GridArea>) {
        match style.get("grid-template-areas") {
            Some(value) => self.parse_grid_template_areas(value),
            None => (Vec::new(), Vec::new()),
        }
    }

    fn parse_grid_template_areas(&self, value: &str) -> (Vec<Vec<String>>, Vec<GridArea>) {
        let rows: Vec<&str> = value.split('"').filter(|s| !s.trim().is_empty()).collect();
        
        if rows.is_empty() {
            return (Vec::new(), Vec::new());
        }

        let mut grid: Vec<Vec<String>> = Vec::new();
        for row in &rows {
            let areas: Vec<String> = row.split_whitespace().map(|s| s.to_string()).collect();
            grid.push(areas);
        }

        let _num_columns = grid.iter().map(|r| r.len()).max().unwrap_or(0);
        let _num_rows = grid.len();

        let mut area_map: std::collections::HashMap<String, GridArea> = std::collections::HashMap::new();

        for (row_idx, row) in grid.iter().enumerate() {
            for (col_idx, area_name) in row.iter().enumerate() {
                if area_name == "." {
                    continue;
                }

                if let Some(area) = area_map.get_mut(area_name) {
                    area.column_end = (col_idx + 1).max(area.column_end);
                    area.row_end = (row_idx + 1).max(area.row_end);
                } else {
                    area_map.insert(area_name.clone(), GridArea {
                        name: area_name.clone(),
                        column_start: col_idx,
                        column_end: col_idx + 1,
                        row_start: row_idx,
                        row_end: row_idx + 1,
                    });
                }
            }
        }

        let areas: Vec<GridArea> = area_map.into_values().collect();
        (grid, areas)
    }

    fn get_grid_area(&self, style: &ComputedStyle) -> Option<String> {
        style.get("grid-area").map(|s| s.trim().to_string())
    }

    fn find_dense_placement(
        &self,
        occupied: &Vec<Vec<bool>>,
        num_columns: usize,
        num_rows: usize,
        start_col: usize,
        start_row: usize,
        auto_flow: &GridAutoFlow,
    ) -> (usize, usize) {
        match auto_flow {
            GridAutoFlow::Column | GridAutoFlow::ColumnDense => {
                for c in 0..num_columns {
                    for r in 0..num_rows {
                        if !occupied[r][c] {
                            return (c, r);
                        }
                    }
                }
                (start_col % num_columns, start_row % num_rows)
            }
            _ => {
                for r in 0..num_rows {
                    for c in 0..num_columns {
                        if !occupied[r][c] {
                            return (c, r);
                        }
                    }
                }
                (start_col % num_columns, start_row % num_rows)
            }
        }
    }

    fn layout_grid(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let box_sizing = self.get_box_sizing(&layout_box.style);
        let template_columns = self.get_grid_template_columns(&layout_box.style);
        let template_rows = self.get_grid_template_rows(&layout_box.style);
        let (row_gap, column_gap) = self.get_grid_gap(&layout_box.style);

        let mut content_width = if layout_box.dimensions.width > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else {
            containing_block.width
                - layout_box.dimensions.margin.horizontal()
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let content_start_x = containing_block.x + layout_box.dimensions.padding.left
            + layout_box.dimensions.border.left;
        let content_start_y = containing_block.y + layout_box.dimensions.padding.top
            + layout_box.dimensions.border.top;

        let num_columns = if template_columns.is_empty() { 1 } else { template_columns.len() };
        let num_rows = template_rows.len().max(1);

        let mut column_widths = vec![0.0_f32; num_columns];
        let mut row_heights = vec![0.0_f32; num_rows];

        let total_fr_columns: f32 = template_columns.iter()
            .filter_map(|t| if let GridTrackSize::Fr(v) = t { Some(*v) } else { None })
            .sum();

        let total_fixed_width: f32 = template_columns.iter()
            .filter_map(|t| if let GridTrackSize::Fixed(v) = t { Some(*v) } else { None })
            .sum();

        let total_column_gap = if num_columns > 1 { column_gap * (num_columns - 1) as f32 } else { 0.0 };
        let available_for_fr = (content_width - total_fixed_width - total_column_gap).max(0.0);

        for (i, track) in template_columns.iter().enumerate() {
            column_widths[i] = match track {
                GridTrackSize::Fixed(v) => *v,
                GridTrackSize::Fr(v) => {
                    if total_fr_columns > 0.0 {
                        (available_for_fr * v / total_fr_columns).max(0.0)
                    } else {
                        0.0
                    }
                }
                GridTrackSize::Auto => 0.0,
                GridTrackSize::MinContent | GridTrackSize::MaxContent => 0.0,
                GridTrackSize::Subgrid { parent_tracks, gap } => {
                    let sub_width: f32 = parent_tracks.iter().map(|t| match t {
                        GridTrackSize::Fixed(v) => *v,
                        GridTrackSize::Fr(v) => if total_fr_columns > 0.0 { (available_for_fr * v / total_fr_columns).max(0.0) } else { 0.0 },
                        _ => 0.0,
                    }).sum();
                    sub_width + gap * (parent_tracks.len().saturating_sub(1)) as f32
                }
            };
        }

        if template_columns.is_empty() {
            column_widths[0] = content_width;
        }

        for (i, track) in template_rows.iter().enumerate() {
            row_heights[i] = match track {
                GridTrackSize::Fixed(v) => *v,
                GridTrackSize::Fr(_) => 0.0,
                GridTrackSize::Auto => 0.0,
                GridTrackSize::MinContent | GridTrackSize::MaxContent => 0.0,
                GridTrackSize::Subgrid { parent_tracks: _, .. } => {
                    0.0
                }
            };
        }

        if template_rows.is_empty() && layout_box.dimensions.height > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                row_heights[0] = layout_box.dimensions.height
                    - layout_box.dimensions.padding.vertical()
                    - layout_box.dimensions.border.vertical();
            } else {
                row_heights[0] = layout_box.dimensions.height;
            }
        }

        let mut grid_items: Vec<GridItem> = Vec::new();
        let non_text_children: Vec<usize> = layout_box.children.iter()
            .enumerate()
            .filter(|(_, child)| !Self::is_text_only(child))
            .map(|(i, _)| i)
            .collect();

        let auto_flow = self.get_grid_auto_flow(&layout_box.style);
        let (_area_grid, areas) = self.get_grid_template_areas(&layout_box.style);
        
        let is_dense = matches!(auto_flow, GridAutoFlow::Dense | GridAutoFlow::RowDense | GridAutoFlow::ColumnDense);
        let mut occupied: Vec<Vec<bool>> = vec![vec![false; num_columns]; num_rows];
        
        let area_name_to_position: std::collections::HashMap<String, (usize, usize, usize, usize)> = 
            areas.iter().map(|a| (a.name.clone(), (a.column_start, a.column_end, a.row_start, a.row_end))).collect();

        let mut current_col = 0;
        let mut current_row = 0;

        for &child_idx in non_text_children.iter() {
            let child = &layout_box.children[child_idx];
            
            let (final_col_start, final_col_end, final_row_start, final_row_end) = 
                if let Some(area_name) = self.get_grid_area(&child.style) {
                    if let Some(&(cs, ce, rs, re)) = area_name_to_position.get(&area_name) {
                        (cs.min(num_columns - 1), ce.min(num_columns), rs.min(num_rows - 1), re.min(num_rows))
                    } else {
                        (0, 1, 0, 1)
                    }
                } else {
                    let (col_start, col_end) = self.get_grid_column(&child.style);
                    let (row_start, row_end) = self.get_grid_row(&child.style);

                    if col_start == 0 && col_end == 1 && row_start == 0 && row_end == 1 {
                        if is_dense {
                            let (dc, dr) = self.find_dense_placement(&occupied, num_columns, num_rows, current_col, current_row, &auto_flow);
                            (dc, (dc + 1).min(num_columns), dr, dr + 1)
                        } else {
                            let start = current_col;
                            let end = (start + 1).min(num_columns);
                            let row = current_row;
                            
                            match auto_flow {
                                GridAutoFlow::Column | GridAutoFlow::ColumnDense => {
                                    current_row += 1;
                                    if current_row >= num_rows {
                                        current_row = 0;
                                        current_col += 1;
                                    }
                                }
                                _ => {
                                    current_col = end;
                                    if current_col >= num_columns {
                                        current_col = 0;
                                        current_row += 1;
                                    }
                                }
                            }
                            
                            (start, end, row, row + 1)
                        }
                    } else {
                        let cs = col_start.min(num_columns - 1);
                        let ce = col_end.min(num_columns);
                        let rs = row_start.min(num_rows - 1);
                        let re = row_end.min(num_rows);
                        (cs, ce.max(cs + 1), rs, re.max(rs + 1))
                    }
                };

            for r in final_row_start..final_row_end.min(num_rows) {
                for c in final_col_start..final_col_end.min(num_columns) {
                    if r < occupied.len() && c < occupied[r].len() {
                        occupied[r][c] = true;
                    }
                }
            }

            let width = if final_col_end > final_col_start {
                column_widths[final_col_start..final_col_end].iter().sum::<f32>()
                    + column_gap * (final_col_end - final_col_start - 1) as f32
            } else {
                column_widths[final_col_start]
            };

            grid_items.push(GridItem {
                child_idx,
                column_start: final_col_start,
                column_end: final_col_end,
                row_start: final_row_start,
                row_end: final_row_end,
                width,
                height: 0.0,
            });
        }

        for grid_item in &mut grid_items {
            let child_idx = grid_item.child_idx;
            let child = &mut layout_box.children[child_idx];

            let child_containing_block = Rect::new(
                content_start_x,
                content_start_y,
                grid_item.width,
                containing_block.height,
            );

            self.layout_box(child, &child_containing_block);
            grid_item.height = child.content_rect.height;

            let row = grid_item.row_start;
            if row < row_heights.len() {
                row_heights[row] = row_heights[row].max(grid_item.height);
            }
        }

        let max_row = grid_items.iter().map(|item| item.row_end).max().unwrap_or(1);
        if row_heights.len() < max_row {
            row_heights.resize(max_row, 0.0);
        }

        let total_row_gap = if num_rows > 1 { row_gap * (num_rows - 1) as f32 } else { 0.0 };
        let total_row_height: f32 = row_heights.iter().sum::<f32>() + total_row_gap;

        for grid_item in &grid_items {
            let child_idx = grid_item.child_idx;
            let child = &mut layout_box.children[child_idx];

            let mut x = content_start_x;
            for i in 0..grid_item.column_start {
                x += column_widths[i] + column_gap;
            }

            let mut y = content_start_y;
            for i in 0..grid_item.row_start {
                y += row_heights[i] + row_gap;
            }

            let row_height: f32 = row_heights[grid_item.row_start..grid_item.row_end]
                .iter()
                .sum::<f32>()
                + row_gap * (grid_item.row_end - grid_item.row_start - 1) as f32;

            child.content_rect.x = x;
            child.content_rect.y = y;
            child.content_rect.width = grid_item.width;
            child.content_rect.height = row_height;
        }

        let mut content_height = if layout_box.dimensions.height > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.height
                    - layout_box.dimensions.padding.vertical()
                    - layout_box.dimensions.border.vertical()
            } else {
                layout_box.dimensions.height
            }
        } else {
            total_row_height
        };

        let (constrained_width, constrained_height) = self.apply_size_constraints(
            content_width,
            content_height,
            &layout_box.dimensions,
        );
        content_width = constrained_width;
        content_height = constrained_height;

        let outer_width = content_width
            + layout_box.dimensions.padding.horizontal()
            + layout_box.dimensions.border.horizontal();
        let outer_height = content_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        layout_box.content_rect = Rect::new(
            containing_block.x + layout_box.dimensions.margin.left,
            containing_block.y + layout_box.dimensions.margin.top,
            outer_width,
            outer_height,
        );
    }

    fn layout_anonymous(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let mut y = containing_block.y;
        let mut max_width = 0.0_f32;
        let mut total_height = 0.0_f32;

        for child in &mut layout_box.children {
            let child_containing_block = Rect::new(
                containing_block.x,
                y,
                containing_block.width,
                containing_block.height,
            );
            
            self.layout_box(child, &child_containing_block);
            
            max_width = max_width.max(child.content_rect.width);
            total_height += child.content_rect.height;
            y = child.content_rect.y + child.content_rect.height;
        }

        if layout_box.content_rect.width == 0.0 {
            layout_box.content_rect.width = if max_width > 0.0 { max_width } else { containing_block.width };
        }
        if layout_box.content_rect.height == 0.0 {
            layout_box.content_rect.height = if total_height > 0.0 { total_height } else { 16.0 };
        }
        
        layout_box.content_rect.x = containing_block.x;
        layout_box.content_rect.y = containing_block.y;
    }

    fn layout_table(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let box_sizing = self.get_box_sizing(&layout_box.style);
        let border_spacing = layout_box.dimensions.border_spacing;
        let table_layout = layout_box.dimensions.table_layout;
        
        let content_width = if layout_box.dimensions.width > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else {
            containing_block.width
                - layout_box.dimensions.margin.horizontal()
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let content_start_x = containing_block.x + layout_box.dimensions.padding.left
            + layout_box.dimensions.border.left;
        let content_start_y = containing_block.y + layout_box.dimensions.padding.top
            + layout_box.dimensions.border.top;

        struct TableRowInfo {
            row_idx: usize,
            cells: Vec<usize>,
        }
        
        struct ColGroupInfo {
            col_widths: Vec<f32>,
            span: usize,
        }
        
        let mut rows_info: Vec<TableRowInfo> = Vec::new();
        let mut col_groups: Vec<ColGroupInfo> = Vec::new();
        
        for (i, child) in layout_box.children.iter().enumerate() {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_display = self.get_display_type(&child.style);
            match child_display {
                DisplayType::TableRow => {
                    let mut cells: Vec<usize> = Vec::new();
                    for (j, grandchild) in child.children.iter().enumerate() {
                        if Self::is_text_only(grandchild) {
                            continue;
                        }
                        let grandchild_display = self.get_display_type(&grandchild.style);
                        if grandchild_display == DisplayType::TableCell {
                            cells.push(j);
                        }
                    }
                    rows_info.push(TableRowInfo { row_idx: i, cells });
                }
                DisplayType::TableHeaderGroup | DisplayType::TableRowGroup | DisplayType::TableFooterGroup => {
                    for (j, grandchild) in child.children.iter().enumerate() {
                        if Self::is_text_only(grandchild) {
                            continue;
                        }
                        let grandchild_display = self.get_display_type(&grandchild.style);
                        if grandchild_display == DisplayType::TableRow {
                            let mut cells: Vec<usize> = Vec::new();
                            for (k, cell) in grandchild.children.iter().enumerate() {
                                if Self::is_text_only(cell) {
                                    continue;
                                }
                                let cell_display = self.get_display_type(&cell.style);
                                if cell_display == DisplayType::TableCell {
                                    cells.push(k);
                                }
                            }
                            rows_info.push(TableRowInfo { row_idx: i * 10000 + j, cells });
                        }
                    }
                }
                DisplayType::TableColumnGroup => {
                    let mut group_widths: Vec<f32> = Vec::new();
                    for col in &child.children {
                        if Self::is_text_only(col) {
                            continue;
                        }
                        let col_display = self.get_display_type(&col.style);
                        if col_display == DisplayType::TableColumn {
                            let width = if col.dimensions.width > 0.0 {
                                col.dimensions.width
                            } else {
                                0.0
                            };
                            let span = if let Some(span_str) = col.style.get("span") {
                                span_str.parse::<usize>().unwrap_or(1)
                            } else {
                                1
                            };
                            for _ in 0..span {
                                group_widths.push(width);
                            }
                        }
                    }
                    if !group_widths.is_empty() {
                        col_groups.push(ColGroupInfo {
                            col_widths: group_widths.clone(),
                            span: group_widths.len(),
                        });
                    }
                }
                DisplayType::TableColumn => {
                    let width = if child.dimensions.width > 0.0 {
                        child.dimensions.width
                    } else {
                        0.0
                    };
                    col_groups.push(ColGroupInfo {
                        col_widths: vec![width],
                        span: 1,
                    });
                }
                _ => {}
            }
        }

        let num_cols = rows_info.iter().map(|r| r.cells.len()).max().unwrap_or(0);
        if num_cols == 0 {
            layout_box.content_rect = Rect::new(
                containing_block.x + layout_box.dimensions.margin.left,
                containing_block.y + layout_box.dimensions.margin.top,
                content_width + layout_box.dimensions.padding.horizontal() + layout_box.dimensions.border.horizontal(),
                layout_box.dimensions.padding.vertical() + layout_box.dimensions.border.vertical(),
            );
            return;
        }
        
        let mut col_widths = vec![0.0_f32; num_cols];
        let mut col_min_widths = vec![0.0_f32; num_cols];
        
        let _total_colgroup_widths: f32 = col_groups.iter()
            .flat_map(|g| g.col_widths.iter())
            .take(num_cols)
            .sum();
        
        for (i, group) in col_groups.iter().enumerate() {
            let start_col = col_groups[..i].iter().map(|g| g.span).sum::<usize>();
            for (j, &width) in group.col_widths.iter().enumerate() {
                if start_col + j < num_cols && width > 0.0 {
                    col_widths[start_col + j] = width;
                    col_min_widths[start_col + j] = width;
                }
            }
        }
        
        for row_info in &rows_info {
            let row_element = if row_info.row_idx < 10000 {
                &layout_box.children[row_info.row_idx]
            } else {
                let group_idx = row_info.row_idx / 10000;
                let tr_idx = row_info.row_idx % 10000;
                &layout_box.children[group_idx].children[tr_idx]
            };
            
            for (col_idx, &cell_idx) in row_info.cells.iter().enumerate() {
                let cell = &row_element.children[cell_idx];
                let child_width = cell.dimensions.width;
                if child_width > 0.0 {
                    col_min_widths[col_idx] = col_min_widths[col_idx].max(child_width);
                }
            }
        }

        let mut actual_content_width = content_width;
        
        if table_layout == TableLayout::Fixed {
            let total_border_spacing = border_spacing * (num_cols + 1) as f32;
            let available_width = content_width - total_border_spacing;
            let col_width = available_width / num_cols as f32;
            col_widths.fill(col_width);
        } else {
            let total_min_width: f32 = col_min_widths.iter().sum();
            let total_border_spacing = border_spacing * (num_cols + 1) as f32;
            
            if layout_box.dimensions.width > 0.0 {
                if total_min_width + total_border_spacing <= content_width {
                    let extra_space = content_width - total_min_width - total_border_spacing;
                    for (i, w) in col_widths.iter_mut().enumerate() {
                        *w = col_min_widths[i] + extra_space / num_cols as f32;
                    }
                } else {
                    col_widths = col_min_widths.clone();
                }
            } else {
                col_widths = col_min_widths.clone();
                actual_content_width = total_min_width + total_border_spacing;
            }
        }

        let empty_cells_setting = layout_box.dimensions.empty_cells;
        let mut row_heights: Vec<f32> = vec![0.0; rows_info.len()];
        let mut y = content_start_y + border_spacing;
        
        for (row_info_idx, row_info) in rows_info.iter().enumerate() {
            let mut max_height = 0.0_f32;
            
            for (col_idx, &cell_idx) in row_info.cells.iter().enumerate() {
                let cell_width = if col_idx < col_widths.len() { col_widths[col_idx] } else { 0.0 };
                
                let row_element = if row_info.row_idx < 10000 {
                    &mut layout_box.children[row_info.row_idx]
                } else {
                    let group_idx = row_info.row_idx / 10000;
                    let tr_idx = row_info.row_idx % 10000;
                    &mut layout_box.children[group_idx].children[tr_idx]
                };
                
                let cell = &mut row_element.children[cell_idx];
                
                let is_empty_cell = cell.children.iter().all(|c| Self::is_text_only(c)) &&
                    self.get_text_content(cell).is_empty();
                
                if is_empty_cell && matches!(empty_cells_setting, EmptyCells::Hide) {
                    cell.content_rect.width = 0.0;
                    cell.content_rect.height = 0.0;
                    continue;
                }
                
                let colspan = if let Some(colspan_str) = cell.style.get("colspan") {
                    colspan_str.parse::<usize>().unwrap_or(1).min(num_cols - col_idx)
                } else {
                    1
                };
                
                let actual_cell_width = if colspan > 1 && col_idx + colspan <= col_widths.len() {
                    col_widths[col_idx..col_idx+colspan].iter().sum::<f32>() 
                        + border_spacing * (colspan - 1) as f32
                } else {
                    cell_width
                };
                
                let cell_containing_block = Rect::new(
                    content_start_x + border_spacing,
                    y,
                    actual_cell_width.max(cell_width),
                    containing_block.height,
                );
                
                self.layout_box(cell, &cell_containing_block);
                
                if col_idx < col_widths.len() {
                    cell.content_rect.width = actual_cell_width.max(cell_width);
                }
                
                max_height = max_height.max(cell.content_rect.height);
            }
            
            row_heights[row_info_idx] = max_height;
            y += max_height + border_spacing;
        }

        let mut y = content_start_y + border_spacing;
        let mut group_heights: std::collections::HashMap<usize, (f32, f32, f32)> = std::collections::HashMap::new();
        
        for (row_info_idx, row_info) in rows_info.iter().enumerate() {
            let row_height = row_heights[row_info_idx];
            
            if row_info.row_idx >= 10000 {
                let group_idx = row_info.row_idx / 10000;
                group_heights.entry(group_idx).or_insert((y, 0.0, actual_content_width));
                group_heights.get_mut(&group_idx).unwrap().1 += row_height + border_spacing;
            }
            
            y += row_height + border_spacing;
        }
        
        for (group_idx, (group_y, group_height, group_width)) in &group_heights {
            let group_element = &mut layout_box.children[*group_idx];
            group_element.content_rect.x = content_start_x;
            group_element.content_rect.y = *group_y;
            group_element.content_rect.width = *group_width;
            group_element.content_rect.height = *group_height;
        }
        
        let mut y = content_start_y + border_spacing;
        for (row_info_idx, row_info) in rows_info.iter().enumerate() {
            let row_height = row_heights[row_info_idx];
            let mut x = content_start_x + border_spacing;
            
            let row_element = if row_info.row_idx < 10000 {
                &mut layout_box.children[row_info.row_idx]
            } else {
                let group_idx = row_info.row_idx / 10000;
                let tr_idx = row_info.row_idx % 10000;
                &mut layout_box.children[group_idx].children[tr_idx]
            };
            
            row_element.content_rect.x = content_start_x + border_spacing;
            row_element.content_rect.y = y;
            row_element.content_rect.width = actual_content_width - 2.0 * border_spacing;
            row_element.content_rect.height = row_height;
            
            for (col_idx, &cell_idx) in row_info.cells.iter().enumerate() {
                let cell = &mut row_element.children[cell_idx];
                cell.content_rect.x = x;
                cell.content_rect.y = y;
                cell.content_rect.height = row_height;
                
                x += if col_idx < col_widths.len() { col_widths[col_idx] } else { 0.0 } + border_spacing;
            }
            
            y += row_height + border_spacing;
        }

        let total_table_width: f32 = col_widths.iter().sum::<f32>() + border_spacing * (num_cols + 1) as f32;
        let total_table_height: f32 = row_heights.iter().sum::<f32>() + border_spacing * (row_heights.len() + 1) as f32;

        let outer_width = total_table_width
            + layout_box.dimensions.padding.horizontal()
            + layout_box.dimensions.border.horizontal();
        let outer_height = total_table_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        layout_box.content_rect = Rect::new(
            containing_block.x + layout_box.dimensions.margin.left,
            containing_block.y + layout_box.dimensions.margin.top,
            outer_width,
            outer_height,
        );
    }

    fn layout_table_row(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        layout_box.content_rect.x = containing_block.x;
        layout_box.content_rect.y = containing_block.y;
        layout_box.content_rect.width = containing_block.width;

        let mut x = containing_block.x;
        let mut max_height = 0.0_f32;
        
        for child in &mut layout_box.children {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_display = self.get_display_type(&child.style);
            if child_display == DisplayType::TableCell {
                child.content_rect.x = x;
                child.content_rect.y = containing_block.y;
                
                if child.dimensions.width > 0.0 {
                    child.content_rect.width = child.dimensions.width;
                }
                
                max_height = max_height.max(child.content_rect.height);
                x += child.content_rect.width;
            }
        }
        
        layout_box.content_rect.height = max_height;
    }

    fn layout_table_cell(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let box_sizing = self.get_box_sizing(&layout_box.style);
        
        let content_width = if layout_box.dimensions.width > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else {
            containing_block.width
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let content_start_x = containing_block.x + layout_box.dimensions.padding.left + layout_box.dimensions.border.left;
        let content_start_y = containing_block.y + layout_box.dimensions.padding.top + layout_box.dimensions.border.top;

        let mut y = content_start_y;
        let mut max_width = 0.0_f32;
        let mut total_height = 0.0_f32;

        for child in &mut layout_box.children {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_containing_block = Rect::new(
                content_start_x,
                y,
                content_width - layout_box.dimensions.padding.horizontal() - layout_box.dimensions.border.horizontal(),
                containing_block.height,
            );
            
            self.layout_box(child, &child_containing_block);
            
            child.content_rect.x = content_start_x;
            child.content_rect.y = y;
            
            max_width = max_width.max(child.content_rect.width);
            total_height += child.content_rect.height;
            y += child.content_rect.height;
        }

        let content_height = if layout_box.dimensions.height > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.height
                    - layout_box.dimensions.padding.vertical()
                    - layout_box.dimensions.border.vertical()
            } else {
                layout_box.dimensions.height
            }
        } else {
            total_height
        };

        let outer_width = if content_width > 0.0 {
            content_width
                + layout_box.dimensions.padding.horizontal()
                + layout_box.dimensions.border.horizontal()
        } else {
            containing_block.width
                + layout_box.dimensions.padding.horizontal()
                + layout_box.dimensions.border.horizontal()
        };
        let outer_height = content_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        layout_box.content_rect = Rect::new(
            containing_block.x,
            containing_block.y,
            outer_width,
            outer_height,
        );
    }

    fn layout_columns(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let box_sizing = self.get_box_sizing(&layout_box.style);
        let column_gap = layout_box.dimensions.column_gap;
        
        let content_width = if layout_box.dimensions.width > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else {
            containing_block.width
                - layout_box.dimensions.margin.horizontal()
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let num_columns = if let Some(count) = layout_box.dimensions.column_count {
            count
        } else if let Some(col_width) = layout_box.dimensions.column_width {
            let col_width_with_gap = col_width + column_gap;
            let max_columns = ((content_width + column_gap) / col_width_with_gap).floor() as usize;
            max_columns.max(1)
        } else {
            1
        };
        
        let num_columns = num_columns.max(1);
        
        let total_gap_width = column_gap * (num_columns - 1) as f32;
        let column_width = (content_width - total_gap_width) / num_columns as f32;

        let content_start_x = containing_block.x + layout_box.dimensions.padding.left
            + layout_box.dimensions.border.left;
        let content_start_y = containing_block.y + layout_box.dimensions.padding.top
            + layout_box.dimensions.border.top;

        let non_text_children: Vec<usize> = layout_box.children.iter()
            .enumerate()
            .filter(|(_, child)| !Self::is_text_only(child))
            .filter(|(_, child)| {
                let pos = self.get_position_type(&child.style);
                pos != PositionType::Absolute && pos != PositionType::Fixed
            })
            .map(|(i, _)| i)
            .collect();

        let total_items = non_text_children.len();
        let items_per_column = if num_columns > 0 && total_items > 0 {
            total_items.div_ceil(num_columns)
        } else {
            0
        };

        let mut column_y_positions: Vec<f32> = vec![content_start_y; num_columns];
        let mut column_last_child_idx: Vec<Option<usize>> = vec![None; num_columns];
        let mut current_column = 0;
        let mut items_in_current_column = 0;

        for &child_idx in &non_text_children {
            let child = &mut layout_box.children[child_idx];
            
            let col_x = if layout_box.dimensions.column_span == ColumnSpan::All {
                content_start_x
            } else {
                content_start_x + current_column as f32 * (column_width + column_gap)
            };
            
            let col_width = if layout_box.dimensions.column_span == ColumnSpan::All {
                content_width
            } else {
                column_width
            };
            
            let y = if layout_box.dimensions.column_span == ColumnSpan::All {
                column_y_positions[0]
            } else {
                column_y_positions[current_column]
            };
            
            let child_containing_block = Rect::new(
                col_x,
                y,
                col_width,
                containing_block.height,
            );
            
            self.layout_box(child, &child_containing_block);
            
            child.content_rect.x = col_x + child.dimensions.margin.left;
            child.content_rect.y = y + child.dimensions.margin.top;
            
            let child_height = child.content_rect.height + child.dimensions.margin.top + child.dimensions.margin.bottom;
            
            if layout_box.dimensions.column_span == ColumnSpan::All {
                for y_pos in column_y_positions.iter_mut() {
                    *y_pos = y + child_height;
                }
                items_in_current_column = 0;
            } else {
                column_y_positions[current_column] = y + child_height;
                column_last_child_idx[current_column] = Some(child_idx);
                items_in_current_column += 1;
                
                if items_in_current_column >= items_per_column && current_column < num_columns - 1 {
                    current_column += 1;
                    items_in_current_column = 0;
                }
            }
        }

        for (col_idx, &child_idx_opt) in column_last_child_idx.iter().enumerate() {
            if let Some(child_idx) = child_idx_opt {
                let child = &layout_box.children[child_idx];
                let margin_bottom = child.dimensions.margin.bottom;
                column_y_positions[col_idx] -= margin_bottom;
            }
        }

        let max_column_height = column_y_positions.iter().cloned().fold(content_start_y, f32::max) - content_start_y;

        let outer_width = content_width
            + layout_box.dimensions.padding.horizontal()
            + layout_box.dimensions.border.horizontal();
        let outer_height = max_column_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        layout_box.content_rect = Rect::new(
            containing_block.x + layout_box.dimensions.margin.left,
            containing_block.y + layout_box.dimensions.margin.top,
            outer_width,
            outer_height,
        );
    }
}

pub fn print_layout_box(layout_box: &LayoutBox, indent: usize) {
    let prefix = "  ".repeat(indent);

    let type_str = match &layout_box.box_type {
        BoxType::BlockNode(elem) => format!("Block({})", elem.tag_name),
        BoxType::InlineNode(elem) => format!("Inline({})", elem.tag_name),
        BoxType::AnonymousBlock { .. } => "Anonymous".to_string(),
    };

    let rect = &layout_box.content_rect;
    println!(
        "{}{}: x={:.1}, y={:.1}, w={:.1}, h={:.1}",
        prefix, type_str, rect.x, rect.y, rect.width, rect.height
    );

    for child in &layout_box.children {
        print_layout_box(child, indent + 1);
    }
}
