use crate::options::{BaseDirection, FixOptions, Strictness};
use crate::report::{ChangeKind, FixReport};
use unicode_bidi::{bidi_class, BidiClass};

/// Stage 3: give a mixed paragraph a stable base direction.
///
/// A pasted paragraph can land in an app with the wrong base direction. When the
/// first strong character and the dominant direction disagree, a single invisible
/// LRM/RLM at the start tells the renderer what to do. Pure text is left alone.
pub(crate) fn stabilize(input: &str, options: &FixOptions, report: &mut FixReport) -> String {
    if options.strictness == Strictness::Light {
        return input.to_string();
    }

    let mut rtl = 0usize;
    let mut ltr = 0usize;
    let mut first_rtl: Option<bool> = None;

    for ch in input.chars() {
        match bidi_class(ch) {
            BidiClass::R | BidiClass::AL => {
                rtl += 1;
                if first_rtl.is_none() {
                    first_rtl = Some(true);
                }
            }
            BidiClass::L => {
                ltr += 1;
                if first_rtl.is_none() {
                    first_rtl = Some(false);
                }
            }
            _ => {}
        }
    }

    if rtl == 0 || ltr == 0 {
        return input.to_string();
    }

    let dominant_rtl = match options.base_direction {
        BaseDirection::Ltr => false,
        BaseDirection::Rtl => true,
        BaseDirection::Auto => {
            if rtl == ltr {
                first_rtl.unwrap_or(false)
            } else {
                rtl > ltr
            }
        }
    };

    let first_is_rtl = first_rtl.unwrap_or(dominant_rtl);
    if first_is_rtl == dominant_rtl {
        return input.to_string();
    }

    let mark = if dominant_rtl { '\u{200F}' } else { '\u{200E}' };
    if input.starts_with(mark) {
        return input.to_string();
    }

    let mut out = String::with_capacity(input.len() + 3);
    out.push(mark);
    out.push_str(input);
    report.add(ChangeKind::DirectionMark, 1);
    out
}
