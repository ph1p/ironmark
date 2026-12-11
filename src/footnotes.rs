//! Shared footnote syntax and per-render reference numbering.

pub(crate) fn label(text: &str) -> Option<(&str, usize)> {
    let text = text.strip_prefix("[^")?;
    for (index, ch) in text.char_indices().take(1000) {
        match ch {
            ']' if index > 0 => return Some((&text[..index], index + 3)),
            '[' | ']' | '\\' => return None,
            ch if ch.is_whitespace() || ch.is_control() => return None,
            _ => {}
        }
    }
    None
}

pub(crate) use render_state::Footnotes;

mod render_state {
    #[cfg(any(feature = "html", feature = "ansi"))]
    use crate::Block;
    use crate::inline::normalize_reference_label;
    use rustc_hash::FxHashMap;
    use std::fmt::Write;

    #[derive(Default)]
    struct Reference {
        number: usize,
        count: usize,
    }

    pub(crate) struct Footnotes {
        labels: FxHashMap<String, usize>,
        references: Vec<Reference>,
        order: Vec<usize>,
        html: bool,
    }

    impl Footnotes {
        #[cfg(any(feature = "html", feature = "ansi"))]
        pub(crate) fn new(definitions: &[Block], html: bool) -> Option<Box<Self>> {
            if definitions.is_empty() {
                return None;
            }
            let mut labels = FxHashMap::default();
            for (index, definition) in definitions.iter().enumerate() {
                if let Block::FootnoteDefinition { label, .. } = definition {
                    labels
                        .entry(normalize_reference_label(label).into_owned())
                        .or_insert(index);
                }
            }
            Some(Box::new(Self {
                labels,
                references: (0..definitions.len())
                    .map(|_| Reference::default())
                    .collect(),
                order: Vec::new(),
                html,
            }))
        }

        pub(crate) fn index(&self, label: &str) -> Option<usize> {
            self.labels
                .get(normalize_reference_label(label).as_ref())
                .copied()
        }

        #[cfg(any(feature = "html", feature = "ansi"))]
        pub(crate) fn definition<'a>(
            &self,
            definitions: &'a [Block],
            position: usize,
        ) -> Option<&'a [Block]> {
            match definitions.get(*self.order.get(position)?)? {
                Block::FootnoteDefinition { children, .. } => Some(children),
                _ => None,
            }
        }

        pub(crate) fn write_reference(&mut self, index: usize, out: &mut String) {
            let reference = &mut self.references[index];
            if reference.count == 0 {
                self.order.push(index);
                reference.number = self.order.len();
            }
            reference.count += 1;
            let number = reference.number;
            if self.html {
                let _ = write!(out, "<sup><a href=\"#fn-{number}\" id=\"fnref-{number}");
                if reference.count > 1 {
                    let _ = write!(out, "-{}", reference.count);
                }
                let _ = write!(
                    out,
                    "\" data-footnote-ref=\"\" aria-describedby=\"footnote-label\">{number}</a></sup>"
                );
            } else {
                let _ = write!(out, "[{number}]");
            }
        }

        #[cfg(feature = "html")]
        pub(crate) fn write_backlinks(&self, position: usize, out: &mut String) {
            let number = position + 1;
            let count = self.references[self.order[position]].count;
            for occurrence in 1..=count {
                let _ = write!(out, " <a href=\"#fnref-{number}");
                if occurrence > 1 {
                    let _ = write!(out, "-{occurrence}");
                }
                let _ = write!(
                    out,
                    "\" class=\"footnote-backref\" data-footnote-backref=\"\" aria-label=\"Back to reference {number}"
                );
                if occurrence > 1 {
                    let _ = write!(out, ", occurrence {occurrence}");
                }
                out.push_str("\">↩</a>");
            }
        }
    }
}

#[cfg(any(feature = "html", feature = "ansi"))]
pub(crate) fn split_definitions(children: &[crate::Block]) -> (&[crate::Block], &[crate::Block]) {
    let end = children
        .iter()
        .rposition(|block| !matches!(block, crate::Block::FootnoteDefinition { .. }))
        .map_or(0, |index| index + 1);
    children.split_at(end)
}
