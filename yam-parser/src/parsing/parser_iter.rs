use crate::ErrorCode;
use crate::parsing::{Event, ScalarValue, Tag, YamParser};
use crate::source::Source;
use crate::source::in_mem::InMemSource;
use alloc::borrow::Cow;
use core::ops::ControlFlow;

#[derive(Default, PartialEq, Eq, Clone, Copy)]
enum State {
    #[default]
    StreamStart,
    InDocument,
    EndDocument,
}

/// Events encountered during
#[derive(Debug, Clone, PartialEq)]
pub enum YamEvent<'de> {
    /// Document start
    DocStart,
    /// Document End
    DocEnd,
    /// Stream End
    StreamEnd,
    /// Alias with `anchor_id`
    Alias(usize),
    /// Scalar value
    Scalar(ScalarValue<'de>),
    /// Sequence start with an anchor_id, and an optional [`Tag`].
    SeqStart(usize, Option<Cow<'de, Tag>>),
    /// Sequence end
    SeqEnd,
    /// Mapping start with an anchor_id, and an optional [`Tag`].
    MapStart(usize, Option<Cow<'de, Tag>>),
    /// Mapping end
    MapEnd,
}

impl YamEvent<'_> {
    #[must_use]
    /// Returns a static string representation of the `YamEvent` enum variant.
    ///
    /// This method provides a simplified and human-readable description of the current
    /// `YamEvent` enum variant without any detail
    ///
    /// # Returns
    ///
    /// A `&'static str` representing the name of the `YamEvent` variant without any details.
    pub fn as_simple_str(&self) -> &'static str {
        match self {
            YamEvent::DocStart => "DocStart",
            YamEvent::DocEnd => "DocEnd",
            YamEvent::StreamEnd => "StreamStart",
            YamEvent::Alias(_) => "Alias",
            YamEvent::Scalar(_) => "Scalar",
            YamEvent::SeqStart(_, _) => "SeqStart",
            YamEvent::SeqEnd => "SeqEnd",
            YamEvent::MapStart(_, _) => "MapStart",
            YamEvent::MapEnd => "MapEnd",
        }
    }
}
/// [`YamParserIter`] is an iterator over a [`YamParser`] instance
pub struct YamParserIter<'de, R: Source<'de>> {
    parser: YamParser<'de, R>,
    state: State,
    error: Option<ErrorCode>,
}

impl<'a> YamParserIter<'a, InMemSource<'a>> {
    /// Create a [`YamParserIter`] in-memory from a [`AsRef<str>`](AsRef).
    pub fn from_str_ref<S: AsRef<str>>(input: &'a S) -> Self {
        Self::new(InMemSource::new(input.as_ref()))
    }
}

impl<'a, R> YamParserIter<'a, R>
where
    R: Source<'a>,
{
    /// Create a new [`YamParserIter`] from a [`Source`].
    pub fn new(input: R) -> Self {
        Self {
            parser: YamParser::new(input),
            state: State::StreamStart,
            error: None,
        }
    }
}

impl<'de, R> Iterator for YamParserIter<'de, R>
where
    R: Source<'de>,
{
    type Item = YamEvent<'de>;

    fn next(&mut self) -> Option<Self::Item> {
        let res = loop {
            match self.state {
                State::StreamStart => break self.process_start(),
                State::InDocument => match self.process_doc() {
                    ControlFlow::Break(flow) => break flow,
                    ControlFlow::Continue(()) => {}
                },
                State::EndDocument => break self.finish_document(),
            }
        };
        match res {
            Err(e) => {
                self.error = Some(e);
                None
            }
            Ok(YamEvent::StreamEnd) => None,
            Ok(res) => Some(res),
        }
    }
}
impl<'de, R: Source<'de>> YamParserIter<'de, R> {
    pub(crate) fn process_start(&mut self) -> Result<YamEvent<'de>, ErrorCode> {
        // Expect a <stream-start>
        let ev = self.parser.next_event_impl()?.0;
        if ev != Event::StreamStart {
            return Err(ErrorCode::UnExpectedEvent {
                expected: "StreamStart",
                found: ev.as_simple_str(),
            });
        }
        // Expect a <doc-start>
        let ev = self.parser.next_event_impl()?.0;
        if !ev.is_doc_start() {
            return Err(ErrorCode::UnExpectedEvent {
                expected: "DocStart",
                found: ev.as_simple_str(),
            });
        }
        self.state = State::InDocument;
        Ok(YamEvent::DocStart)
    }

    pub(crate) fn process_doc(&mut self) -> ControlFlow<Result<YamEvent<'de>, ErrorCode>> {
        let ev = match self.parser.next_event_impl() {
            Ok(ev) => ev.0,
            Err(err) => return ControlFlow::Break(Err(err)),
        };
        match ev {
            // Ignored events
            Event::Nothing | Event::Alias(_) | Event::Comment(_) => ControlFlow::Continue(()),
            // Unexpected events
            Event::StreamStart => ControlFlow::Break(Err(ErrorCode::UnExpectedEvent {
                expected: "StreamStart",
                found: ev.as_simple_str(),
            })),
            Event::StreamEnd => ControlFlow::Break(Err(ErrorCode::UnExpectedEvent {
                expected: "StreamEnd",
                found: ev.as_simple_str(),
            })),
            Event::DocumentStart(_) => ControlFlow::Break(Err(ErrorCode::UnExpectedEvent {
                expected: "DocumentStart",
                found: ev.as_simple_str(),
            })),

            Event::DocumentEnd => {
                self.state = State::EndDocument;
                ControlFlow::Break(Ok(YamEvent::DocEnd))
            }

            Event::Scalar(a) => ControlFlow::Break(Ok(YamEvent::Scalar(a))),
            Event::SequenceStart(alias, tag) => {
                ControlFlow::Break(Ok(YamEvent::SeqStart(alias, tag)))
            }
            Event::SequenceEnd => ControlFlow::Break(Ok(YamEvent::SeqEnd)),
            Event::MappingStart(alias, tag) => {
                ControlFlow::Break(Ok(YamEvent::MapStart(alias, tag)))
            }
            Event::MappingEnd => ControlFlow::Break(Ok(YamEvent::MapEnd)),
        }
    }

    pub(crate) fn finish_document(&mut self) -> Result<YamEvent<'de>, ErrorCode> {
        // Expect a <stream-start>
        let ev = self.parser.next_event_impl()?.0;
        if ev != Event::StreamEnd {
            return Err(ErrorCode::UnExpectedEvent {
                expected: "StreamStart",
                found: ev.as_simple_str(),
            });
        }

        Ok(YamEvent::StreamEnd)
    }
}
