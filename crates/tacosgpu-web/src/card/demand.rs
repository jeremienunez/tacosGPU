//! What the card of a browser is told once, as JSON: its limits, its buffers, its kernels and the
//! calls that it holds ready. What is asked at each token goes by numbers instead.
use std::fmt::Write;
use tacosgpu_gpu::{Access, Feature, Limit, Order, Pipeline, User, Wanted};

/// Open the card with these limits and these functions.
pub fn opening(limits: &[(Limit, u64)], features: &[Feature]) -> String {
    let mut out = String::from("{\"limits\":");
    object(&mut out, limits.iter().map(|&(limit, value)| (limit.name(), value.to_string())));
    out.push_str(",\"features\":");
    list(&mut out, features, |out, feature| text(out, feature.name()));
    out.push('}');
    out
}

/// Take these buffers: the bytes of each, and whether the host reads it.
pub fn buffers(wanted: &[Wanted]) -> String {
    let mut out = String::new();
    list(&mut out, wanted, |out, one| {
        put(out, format_args!("[{},{}]", one.bytes, one.user == User::Host));
    });
    out
}

/// Compile these kernels. A text that several of them share is given once.
pub fn kernels(all: &[Pipeline]) -> String {
    let (mut texts, mut places) = (Vec::new(), Vec::new());
    for kernel in all {
        let source = kernel.source();
        let place = texts.iter().position(|text| *text == source).unwrap_or(texts.len());
        if place == texts.len() {
            texts.push(source);
        }
        places.push(place);
    }
    let mut out = String::from("{\"texts\":");
    list(&mut out, &texts, |out, one| text(out, one));
    out.push_str(",\"kernels\":");
    list(&mut out, all.iter().zip(places), |out, (kernel, place)| {
        out.push_str("{\"name\":");
        text(out, &kernel.name);
        put(out, format_args!(",\"text\":{place},\"entry\":"));
        text(out, kernel.entry.name);
        out.push_str(",\"constants\":");
        let constants = kernel.constants.iter();
        object(out, constants.map(|(name, value)| (*name, value.value().to_string())));
        out.push_str(",\"slots\":");
        list(out, &kernel.slots, |out, slot| {
            put(out, format_args!("[{},{}]", slot.binding, slot.access == Access::Write));
        });
        out.push('}');
    });
    out.push('}');
    out
}

/// Hold these calls ready: the kernel of each, its groups, then what its bindings are given.
pub fn calls(orders: &[Order]) -> String {
    let mut out = String::new();
    list(&mut out, orders, |out, order| {
        let [across, down] = order.groups;
        put(out, format_args!("[{},[{across},{down}],", order.kernel));
        list(out, &order.given, |out, one| {
            let (span, binding) = (one.span, one.binding);
            let (buffer, start, bytes) = (span.buffer.0, span.start, span.bytes);
            put(out, format_args!("[{binding},{buffer},{start},{bytes}]"));
        });
        out.push(']');
    });
    out
}

fn put(out: &mut String, written: std::fmt::Arguments<'_>) {
    out.write_fmt(written).expect("a text takes what is written in it");
}

fn list<T>(
    out: &mut String,
    items: impl IntoIterator<Item = T>,
    mut item: impl FnMut(&mut String, T),
) {
    out.push('[');
    for (place, one) in items.into_iter().enumerate() {
        if place > 0 {
            out.push(',');
        }
        item(out, one);
    }
    out.push(']');
}

/// Numbers by their names.
fn object<'n>(out: &mut String, fields: impl Iterator<Item = (&'n str, String)>) {
    out.push('{');
    for (place, (name, value)) in fields.enumerate() {
        if place > 0 {
            out.push(',');
        }
        text(out, name);
        put(out, format_args!(":{value}"));
    }
    out.push('}');
}

fn text(out: &mut String, text: &str) {
    out.push('"');
    for letter in text.chars() {
        match letter {
            '"' | '\\' => out.extend(['\\', letter]),
            letter if letter.is_control() => put(out, format_args!("\\u{:04x}", letter as u32)),
            letter => out.push(letter),
        }
    }
    out.push('"');
}
