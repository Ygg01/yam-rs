use crate::parsing::char_utils::{
    as_hex, is_alpha, is_anchor_char, is_blank, is_blank_or_break, is_blank_or_breakz, is_break,
    is_breakz, is_flow, is_tag_char, is_uri_char,
};
use crate::parsing::{ChompIndicator, TokenType};
use fearless_simd::SimdMask;

use crate::source::Source;
use crate::{ErrorCode, Marker, ScalarType, ScanResult, Span, YamlResult};
use alloc::borrow::Cow;
use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use fearless_simd::{Bytes, Level, Simd, SimdBase, dispatch, u8x16};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SkipTabs {
    Yes,
    No,
    Result { any_tabs: bool, has_yaml_ws: bool },
}

impl SkipTabs {
    pub(crate) fn found_tabs(self) -> bool {
        matches!(self, SkipTabs::Result { any_tabs: true, .. })
    }

    #[must_use]
    pub(crate) fn has_valid_yaml_ws(self) -> bool {
        matches!(
            self,
            SkipTabs::Result {
                has_yaml_ws: true,
                ..
            }
        )
    }

    #[must_use]
    pub(crate) fn is_ignore_tabs(self) -> bool {
        matches!(self, SkipTabs::Yes)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Token<'input> {
    pub span: Span,
    pub token_type: TokenType<'input>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SimpleKey {
    possible: bool,
    required: bool,
    token_number: usize,
    mark: Marker,
}

impl SimpleKey {
    fn new(mark: Marker) -> SimpleKey {
        SimpleKey {
            possible: false,
            required: false,
            token_number: 0,
            mark,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Indent {
    indent: u32,
    needs_block_end: bool,
}

#[derive(Debug, PartialEq)]
enum ImplicitMappingState {
    /// It is possible there is an implicit mapping.
    ///
    /// This state is the one when we have just encountered the opening `[`. We need more context
    /// to know whether an implicit mapping follows.
    Possible,
    /// We are inside the implicit mapping.
    ///
    /// Note that this state is not set immediately (we need to have encountered the `:` to know).
    Inside,
}

/// Scanner used by [`YamParser`]
///
/// It provides common functionality over the input source.
#[allow(clippy::struct_excessive_bools)] // TODO maybe too much bools?
pub struct YamScanner<'input, S> {
    src: S,
    pub(crate) mark: Marker,
    tokens: VecDeque<Token<'input>>,
    pub(crate) error: Option<ErrorCode>,
    simd_level: Level,
    simple_keys: Vec<SimpleKey>,
    indents: Vec<Indent>,
    implicit_flow_mapping_states: Vec<ImplicitMappingState>,
    stream_end_reached: bool,
    tokens_available: bool,
    simple_key_allowed: bool,
    pub(crate) stream_start_produced: bool,
    pub(crate) stream_end_produced: bool,
    leading_whitespace: bool,
    flow_mapping_started: bool,

    adjacent_value_allowed_at: usize,
    tokens_parsed: usize,
    flow_level: u32,
    indent: u32,
}

pub(crate) enum ScanningResult<'input> {
    Break(Cow<'input, str>),
    Continue(Vec<u8>),
    Error(ErrorCode),
}

impl<'input, S: Source<'input>> YamScanner<'input, S> {
    pub fn new(src: S) -> YamScanner<'input, S> {
        YamScanner {
            simd_level: Level::new(),
            src,
            mark: Marker {
                pos: 0,
                col: 1,
                line: 1,
            },
            tokens: VecDeque::new(),
            implicit_flow_mapping_states: Vec::new(),
            error: None,
            simple_keys: Vec::new(),
            indents: Vec::new(),

            stream_end_reached: false,
            tokens_available: false,
            stream_start_produced: false,
            simple_key_allowed: true,
            leading_whitespace: true,
            flow_mapping_started: false,
            stream_end_produced: false,

            adjacent_value_allowed_at: 0,
            flow_level: 0,
            indent: 0,
            tokens_parsed: 0,
        }
    }

    fn get_span(&self, start: Marker) -> Span {
        Span {
            start,
            end: self.mark,
        }
    }

    pub(crate) fn next_token(&mut self) -> YamlResult<Token<'input>> {
        if self.stream_end_produced {
            return Ok(Token {
                span: Span {
                    start: Marker::default(),
                    end: Marker::default(),
                },
                token_type: TokenType::StreamEnd,
            });
        }

        if !self.tokens_available {
            self.fetch_more_tokens()?;
        }

        let Some(tok) = self.tokens.pop_front() else {
            return Err(ErrorCode::UnexpectedEof);
        };
        self.token_popped(&tok);

        Ok(tok)
    }

    /// Moves the next token into `slot`.
    ///
    /// This works like [`Iterator::next`], but on failure it returns the error that stopped the
    /// scanner (or `unexpected eof` after the stream end), and it writes the token straight into
    /// `slot`. Passing the large token through several return values is noticeably slower.
    pub(crate) fn next_token_into(&mut self, slot: &mut Option<Token<'input>>) -> YamlResult<()> {
        if self.error.is_none() && !self.stream_end_reached {
            let fetched = if self.tokens_available {
                Ok(())
            } else {
                self.fetch_more_tokens()
            };
            match fetched {
                Ok(()) => {
                    *slot = self.tokens.pop_front();
                    if let Some(tok) = slot {
                        self.token_popped(tok);
                        return Ok(());
                    }
                    self.error = Some(ErrorCode::UnexpectedEof);
                }
                Err(e) => self.error = Some(e),
            }
        }
        Err(match &self.error {
            Some(e) => e.clone(),
            None => ErrorCode::new_str(self.mark, "unexpected eof"),
        })
    }

    #[inline]
    fn token_popped(&mut self, tok: &Token<'input>) {
        self.tokens_available = false;
        self.tokens_parsed += 1;

        if matches!(tok.token_type, TokenType::StreamEnd) {
            self.stream_end_reached = true;
            self.stream_end_produced = true;
        }
    }

    fn fetch_more_tokens(&mut self) -> ScanResult {
        let mut need_more;
        loop {
            if self.tokens.is_empty() {
                need_more = true;
            } else {
                need_more = false;
                self.stale_simple_keys()?;
                for sk in &self.simple_keys {
                    if sk.possible && sk.token_number == self.tokens_parsed {
                        need_more = true;
                        break;
                    }
                }
            }

            if !need_more {
                break;
            }

            self.fetch_next_token()?;
        }
        self.tokens_available = true;

        Ok(())
    }

    #[inline]
    fn process_start(&mut self) -> Option<ScanResult> {
        if self.next_char_is(b'%') {
            Some(self.fetch_directive())
        } else if self.next_is_document_start() {
            Some(self.fetch_document_indicator(TokenType::DocumentStart))
        } else if self.next_is_document_end() {
            Some(self.finish_document())
        } else {
            None
        }
    }

    fn next_char_is(&mut self, chr: u8) -> bool {
        self.src.peekz(0) == chr
    }

    fn next_is_document_start(&mut self) -> bool {
        self.src.next_is_three(b'-') && is_blank_or_breakz(self.src.peekz(3))
    }

    fn next_is_document_end(&mut self) -> bool {
        self.src.next_is_three(b'.') && is_blank_or_breakz(self.src.peekz(3))
    }

    fn fetch_next_token(&mut self) -> ScanResult {
        if !self.stream_start_produced {
            self.fetch_stream_start();
            return Ok(());
        }

        self.skip_to_next_token()?;
        self.stale_simple_keys()?;

        let mark = self.mark;
        self.unroll_indent(mark.col);

        if self.src.buf_is_empty() {
            self.fetch_stream_end()?;
            return Ok(());
        }

        if self.mark.col == 1
            && let Some(res) = self.process_start()
        {
            return res;
        }

        if self.mark.col < self.indent {
            return Err(ErrorCode::new_str(self.mark, "invalid indentation"));
        }

        self.fetch_main_loop()
    }

    fn fetch_stream_end(&mut self) -> ScanResult {
        // If the stream ended, we won't have more context. We can stall all the simple keys we
        // had. If one was required, however, that was an error, and we must propagate it.
        for sk in &mut self.simple_keys {
            if sk.required && sk.possible {
                return Err(ErrorCode::new_str(self.mark, "simple key expected"));
            }
            sk.possible = false;
        }

        self.unroll_indent(0);
        self.remove_simple_key()?;
        self.simple_key_allowed = false;
        let span = Span::empty(self.mark);

        self.tokens.push_back(Token {
            span,
            token_type: TokenType::StreamEnd,
        });
        Ok(())
    }

    fn fetch_document_indicator(&mut self, token_type: TokenType<'input>) -> ScanResult {
        self.unroll_indent(0);
        self.remove_simple_key()?;
        self.simple_key_allowed = false;

        let mark = self.mark;

        self.skip_n_non_blank(3);

        let span = Span::new(mark, self.mark);

        self.tokens.push_back(Token { span, token_type });
        Ok(())
    }

    fn fetch_stream_start(&mut self) {
        let mark = self.mark;
        self.indent = 0;
        self.stream_start_produced = true;
        self.simple_key_allowed = true;
        self.tokens.push_back(Token {
            span: Span::new(mark, self.mark),
            token_type: TokenType::StreamStart,
        });
        self.simple_keys.push(SimpleKey::new(Marker::default()));
    }

    fn fetch_main_loop(&mut self) -> ScanResult {
        self.src.ensure_lookahead(2);
        let c = self.src.peekz(0);
        let nc = self.src.peekz(1);
        match [c, nc] {
            [b'[', _] => self.fetch_flow_collection_start(TokenType::FlowSequenceStart),
            [b'{', _] => self.fetch_flow_collection_start(TokenType::FlowMappingStart),
            [b']', _] => self.fetch_flow_collection_end(TokenType::FlowSequenceEnd),
            [b'}', _] => self.fetch_flow_collection_end(TokenType::FlowMappingEnd),
            [b',', _] => self.fetch_flow_entry(),
            [b'-', x] if is_blank_or_breakz(x) => self.fetch_block_entry(),
            [b'?', x] if is_blank_or_breakz(x) => self.fetch_key(),
            [b':', x] if is_blank_or_breakz(x) => self.fetch_value(),
            [b':', x]
                if self.flow_level > 0
                    && (is_flow(x) || self.mark.pos == self.adjacent_value_allowed_at) =>
            {
                self.fetch_flow_value()
            }

            [b'*', _] => self.fetch_anchor(true),
            [b'&', _] => self.fetch_anchor(false),
            [b'!', _] => self.fetch_tag(),
            [b'|', _] if self.flow_level == 0 => self.fetch_block_scalar(true),
            [b'>', _] if self.flow_level == 0 => self.fetch_block_scalar(false),
            [b'\'', _] => self.fetch_flow_scalar(true),
            [b'"', _] => self.fetch_flow_scalar(false),
            [b'-', x] if !is_blank_or_break(x) => self.fetch_plain_scalar(),
            [b':' | b'?', x] if !is_blank_or_break(x) && self.flow_level == 0 => {
                self.fetch_plain_scalar()
            }
            [b'%' | b'@' | b'`', _] => {
                let chr = self.src.peek_char();
                Err(ErrorCode::new_str(
                    self.mark,
                    &format!("Unexpected character `{chr}`"),
                ))
            }
            _ => self.fetch_plain_scalar(),
        }
    }

    fn fetch_flow_collection_start(&mut self, token_type: TokenType<'input>) -> ScanResult {
        self.save_simple_key();

        self.roll_one_col_indent();
        self.increase_flow_level()?;

        self.simple_key_allowed = true;

        let start_mark = self.mark;
        self.skip_non_blank();

        if token_type == TokenType::FlowMappingStart {
            self.flow_mapping_started = true;
        } else {
            self.implicit_flow_mapping_states
                .push(ImplicitMappingState::Possible);
        }

        let span = self.get_span(start_mark);

        self.skip_ws_to_eol(SkipTabs::Yes, false)?;
        self.tokens.push_back(Token { span, token_type });

        Ok(())
    }

    fn fetch_flow_collection_end(&mut self, token_type: TokenType<'input>) -> ScanResult {
        self.remove_simple_key()?;
        self.decrease_flow_level();

        self.simple_key_allowed = false;

        if matches!(token_type, TokenType::FlowSequenceEnd) {
            self.end_implicit_mapping(self.mark);
            self.implicit_flow_mapping_states.pop();
        }

        let start_mark = self.mark;
        self.skip_non_blank();
        self.skip_ws_to_eol(SkipTabs::Yes, false)?;

        if self.flow_level > 0 {
            self.adjacent_value_allowed_at = self.mark.pos;
        }

        let span = self.get_span(start_mark);
        self.tokens.push_back(Token { span, token_type });
        Ok(())
    }

    fn end_implicit_mapping(&mut self, mark: Marker) {
        if let Some(implicit_mapping) = self.implicit_flow_mapping_states.last_mut()
            && *implicit_mapping == ImplicitMappingState::Inside
        {
            self.flow_mapping_started = false;
            *implicit_mapping = ImplicitMappingState::Possible;
            let span = self.get_span(mark);
            self.tokens.push_back(Token {
                span,
                token_type: TokenType::FlowMappingEnd,
            });
        }
    }

    fn fetch_plain_scalar(&mut self) -> ScanResult {
        self.save_simple_key();
        self.simple_key_allowed = false;

        let tok = self.scan_plain_scalar()?;

        self.tokens.push_back(tok);
        Ok(())
    }

    fn fetch_flow_entry(&mut self) -> ScanResult {
        self.remove_simple_key()?;
        self.simple_key_allowed = true;

        self.end_implicit_mapping(self.mark);

        let start_mark = self.mark;
        self.skip_non_blank();
        self.skip_ws_to_eol(SkipTabs::Yes, false)?;

        let span = self.get_span(start_mark);
        self.tokens.push_back(Token {
            token_type: TokenType::FlowEntry,
            span,
        });
        Ok(())
    }

    fn fetch_block_entry(&mut self) -> ScanResult {
        if self.flow_level > 0 {
            // - * only allowed in block
            return Err(ErrorCode::new_str(
                self.mark,
                r#""-" is only valid inside a block"#,
            ));
        }
        // Check if we are allowed to start a new entry.
        if !self.simple_key_allowed {
            return Err(ErrorCode::new_str(
                self.mark,
                "block sequence entries are not allowed in this context",
            ));
        }

        // ???, fixes test G9HC.
        if let Some(Token {
            span,
            token_type: TokenType::Anchor(..) | TokenType::Tag { .. },
        }) = self.tokens.back()
            && self.mark.col == 1
            && span.start.col == 1
            && self.indent > 0
        {
            return Err(ErrorCode::new_str(
                self.mark,
                "block sequence entries are not allowed in this context",
            ));
        }

        // Skip over the `-`.
        let mark = self.mark;
        self.skip_non_blank();

        // generate BLOCK-SEQUENCE-START if indented
        self.roll_indent(mark.col, None, TokenType::BlockSequenceStart, mark);
        let res = self.skip_ws_to_eol(SkipTabs::Yes, false)?;
        if res.found_tabs() && (b'-' == self.src.peekz(0)) && is_blank_or_break(self.src.peekz(1)) {
            return Err(ErrorCode::new_str(
                self.mark,
                "'-' must be followed by a valid YAML whitespace",
            ));
        }

        self.skip_ws_to_eol(SkipTabs::No, res.has_valid_yaml_ws())?;

        if is_break(self.src.peekz(0)) || is_flow(self.src.peekz(0)) {
            self.roll_one_col_indent();
        }

        self.remove_simple_key()?;
        self.simple_key_allowed = true;

        let span = self.get_span(mark);
        self.tokens.push_back(Token {
            span,
            token_type: TokenType::BlockEntry,
        });

        Ok(())
    }

    fn fetch_key(&mut self) -> ScanResult {
        let start_mark = self.mark;
        if self.flow_level == 0 {
            // Check if we are allowed to start a new key (not necessarily simple).
            if !self.simple_key_allowed {
                return Err(ErrorCode::new_str(
                    self.mark,
                    "mapping keys are not allowed in this context",
                ));
            }
            self.roll_indent(
                start_mark.col,
                None,
                TokenType::BlockMappingStart,
                start_mark,
            );
        } else {
            // The scanner, upon emitting a `Key`, will prepend a `MappingStart` event.
            self.flow_mapping_started = true;
        }

        self.remove_simple_key()?;

        self.simple_key_allowed = self.flow_level == 0;

        self.skip_non_blank();
        self.skip_yaml_whitespace()?;
        if self.src.peekz(0) == b'\t' {
            return Err(ErrorCode::new_str(
                self.mark,
                "tabs disallowed in this context",
            ));
        }
        let span = self.get_span(start_mark);
        self.tokens.push_back(Token {
            span,
            token_type: TokenType::Key,
        });
        Ok(())
    }

    #[allow(clippy::cast_possible_truncation)]
    fn skip_yaml_whitespace(&mut self) -> ScanResult {
        let mut need_whitespace = true;
        loop {
            match self.src.peekz(0) {
                b' ' => {
                    self.skip_blank();

                    need_whitespace = false;
                }
                b'\n' | b'\r' => {
                    self.src.ensure_lookahead(2);
                    self.skip_linebreak();
                    if self.flow_level == 0 {
                        self.simple_key_allowed = true;
                    }
                    need_whitespace = false;
                }
                b'#' => {
                    #[cfg(feature = "comment")]
                    {
                        let token = self.scan_comment();
                        self.tokens.push_back(token);
                    }
                    #[cfg(not(feature = "comment"))]
                    {
                        let comment_length = self.src.skip_while_non_breakz();
                        self.mark.pos += comment_length;
                        self.mark.col += comment_length as u32;
                    }
                }
                _ => break,
            }
        }

        if need_whitespace {
            Err(ErrorCode::new_str(self.mark, "expected whitespace"))
        } else {
            Ok(())
        }
    }

    fn fetch_value(&mut self) -> ScanResult {
        let sk = self.simple_keys.last().unwrap().clone();
        let start_mark = self.mark;
        let is_implicit_flow_mapping =
            !self.implicit_flow_mapping_states.is_empty() && !self.flow_mapping_started;
        if is_implicit_flow_mapping {
            *self.implicit_flow_mapping_states.last_mut().unwrap() = ImplicitMappingState::Inside;
        }

        // Skip over ':'.
        self.skip_non_blank();
        if self.src.peekz(0) == b'\t'
            && !self
                .skip_ws_to_eol(SkipTabs::Yes, false)?
                .has_valid_yaml_ws()
            && (self.src.peekz(0) == b'-' || is_alpha(self.src.peekz(0)))
        {
            return Err(ErrorCode::new_str(
                self.mark,
                "':' must be followed by a valid YAML whitespace",
            ));
        }

        if sk.possible {
            // insert simple key
            let tok = Token {
                span: Span::empty(sk.mark),
                token_type: TokenType::Key,
            };
            self.insert_token(sk.token_number - self.tokens_parsed, tok);
            if is_implicit_flow_mapping {
                if sk.mark.line < start_mark.line {
                    return Err(ErrorCode::new_str(
                        start_mark,
                        "illegal placement of ':' indicator",
                    ));
                }
                self.insert_token(
                    sk.token_number - self.tokens_parsed,
                    Token {
                        span: Span::empty(sk.mark),
                        token_type: TokenType::FlowMappingStart,
                    },
                );
            }

            // Add the BLOCK-MAPPING-START token if needed.
            self.roll_indent(
                sk.mark.col,
                Some(sk.token_number),
                TokenType::BlockMappingStart,
                sk.mark,
            );
            self.roll_one_col_indent();

            self.simple_keys.last_mut().unwrap().possible = false;
            self.simple_key_allowed = false;
        } else {
            if is_implicit_flow_mapping {
                self.tokens.push_back(Token {
                    span: Span::empty(start_mark),
                    token_type: TokenType::FlowMappingStart,
                });
            }
            // The ':' indicator follows a complex key.
            if self.flow_level == 0 {
                if !self.simple_key_allowed {
                    return Err(ErrorCode::new_str(
                        start_mark,
                        "mapping values are not allowed in this context",
                    ));
                }

                self.roll_indent(
                    start_mark.col,
                    None,
                    TokenType::BlockMappingStart,
                    start_mark,
                );
            }
            self.roll_one_col_indent();

            self.simple_key_allowed = self.flow_level == 0;
        }
        self.tokens.push_back(Token {
            span: Span::empty(start_mark),
            token_type: TokenType::Value,
        });

        Ok(())
    }

    fn fetch_flow_value(&mut self) -> ScanResult {
        let nc = self.src.peekz(1);

        // If we encounter a ':' inside a flow collection, and it is not immediately
        // followed by a blank or breakz:
        //   - We must check whether an adjacent value is allowed
        //     `["a":[]]` is valid. If the key is double-quoted, no need for a space. This
        //     is needed for JSON compatibility.
        //   - If not, we must ensure there is a space after the ':' and before its value.
        //     `[a: []]` is valid while `[a:[]]` isn't. `[a:b]` is treated as `["a:b"]`.
        //   - But if the value is empty (null), then it's okay.
        // The last line is for YAMLs like `[a:]`. The ':' is followed by a ']' (which is a
        // flow character), but the ']' is not the value. The value is an invisible empty
        // space which is represented as null ('~').
        if self.mark.pos != self.adjacent_value_allowed_at && matches!(nc, b'[' | b'{') {
            return Err(ErrorCode::new_str(
                self.mark,
                "':' may not precede any of `[{` in flow mapping",
            ));
        }

        self.fetch_value()
    }

    fn fetch_anchor(&mut self, is_alias: bool) -> ScanResult {
        self.save_simple_key();
        self.simple_key_allowed = false;

        let tok = self.scan_anchor(is_alias)?;

        self.tokens.push_back(tok);

        Ok(())
    }

    fn fetch_tag(&mut self) -> ScanResult {
        self.save_simple_key();
        self.simple_key_allowed = false;

        let tok = self.scan_tag()?;
        self.tokens.push_back(tok);
        Ok(())
    }

    fn fetch_block_scalar(&mut self, is_literal: bool) -> ScanResult {
        self.save_simple_key();
        self.simple_key_allowed = true;
        self.scan_block_scalar(is_literal)?;

        Ok(())
    }

    fn fetch_flow_scalar(&mut self, single: bool) -> ScanResult {
        self.save_simple_key();
        self.simple_key_allowed = false;

        let tok = self.scan_flow_scalar(single)?;

        // From spec: To ensure JSON compatibility, if a key inside a flow mapping is JSON-like,
        // YAML allows the following value to be specified adjacent to the “:”.
        self.skip_to_next_token()?;
        self.adjacent_value_allowed_at = self.mark.pos;

        self.tokens.push_back(tok);
        Ok(())
    }

    fn fetch_directive(&mut self) -> ScanResult {
        self.unroll_indent(0);
        self.remove_simple_key()?;

        self.simple_key_allowed = false;

        let tok = self.scan_directive()?;
        self.tokens.push_back(tok);

        Ok(())
    }

    fn finish_document(&mut self) -> ScanResult {
        self.fetch_document_indicator(TokenType::DocumentEnd)?;
        self.skip_ws_to_eol(SkipTabs::Yes, false)?;
        if is_breakz(self.src.peekz(0)) || self.src.peekz(0) == b'#' {
            Ok(())
        } else {
            Err(ErrorCode::new_str(
                self.mark,
                "Invalid content after document end marker",
            ))
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    fn skip_n_non_blank(&mut self, count: usize) {
        self.src.skip(count);

        self.mark.pos += count;
        self.mark.col += count as u32;
        self.leading_whitespace = false;
    }

    fn skip_ws_to_eol(
        &mut self,
        skip_tabs: SkipTabs,
        prev_ws: bool,
    ) -> Result<SkipTabs, ErrorCode> {
        let (n_bytes, result) = self.src.skip_ws_to_eol(skip_tabs.is_ignore_tabs(), prev_ws);

        self.mark.col += n_bytes;
        self.mark.pos += n_bytes as usize;
        result.map_err(|message| ErrorCode::new_str(self.mark, message))
    }

    #[inline]
    fn skip_linebreak(&mut self) {
        self.src.ensure_lookahead(2);
        let c = self.src.peekz(0);
        let nc = self.src.peekz(1);
        match [c, nc] {
            [b'\r', b'\n'] => {
                self.mark.pos += 2;
                self.mark.col = 1;
                self.mark.line += 1;
                self.leading_whitespace = true;
                self.src.skip(2);
            }
            // A lone `\r` is also a line break (`b-break ::= CR LF | CR | LF`)
            [b'\n' | b'\r', _] => {
                self.mark.pos += 1;
                self.mark.col = 1;
                self.mark.line += 1;
                self.leading_whitespace = true;
                self.src.skip(1);
            }
            _ => {}
        }
    }

    fn skip_blank(&mut self) {
        self.src.skip(1);

        self.mark.pos += 1;
        self.mark.col += 1;
    }

    fn skip_non_blank(&mut self) {
        self.src.skip(1);

        self.mark.pos += 1;
        self.mark.col += 1;
        self.leading_whitespace = false;
    }

    fn is_within_block(&self) -> bool {
        !self.indents.is_empty()
    }

    #[allow(clippy::cast_possible_truncation)]
    fn skip_to_next_token(&mut self) -> ScanResult {
        loop {
            match self.src.peekz(0) {
                // Tabs may not be used as indentation.
                // "Indentation" only exists as long as a block is started, but does not exist
                // inside flow-style constructs. Tabs are allowed as part of leading
                // whitespaces outside of indentation.
                // If a flow-style construct is in an indented block, its contents must still be
                // indented. Also, tabs are allowed anywhere in it if it has no content.
                b'\t'
                    if self.is_within_block()
                        && self.leading_whitespace
                        && self.mark.col < self.indent =>
                {
                    self.skip_ws_to_eol(SkipTabs::Yes, false)?;
                    // If we have content on that line with a tab, return an error.
                    if !is_breakz(self.src.peekz(0)) {
                        return Err(ErrorCode::new_str(
                            self.mark,
                            "tabs disallowed within this context (block indentation)",
                        ));
                    }
                }
                b' ' => self.skip_spaces(usize::MAX),
                b'\t' => self.skip_blank(),
                b'\n' | b'\r' => {
                    // ? self.src.lookahead(2);
                    self.skip_linebreak();
                    if self.flow_level == 0 {
                        self.simple_key_allowed = true;
                    }
                }
                #[cfg(not(feature = "comment"))]
                b'#' => {
                    let comment_length = self.src.skip_while_non_breakz();
                    self.mark.pos += comment_length;
                    self.mark.col += comment_length as u32;
                }
                #[cfg(feature = "comment")]
                b'#' => {
                    let token = self.scan_comment();
                    self.tokens.push_back(token);
                }
                _ => break,
            }
        }
        Ok(())
    }

    #[allow(clippy::cast_possible_truncation)]
    fn scan_directive(&mut self) -> YamlResult<Token<'input>> {
        let start_mark = self.mark;
        self.skip_non_blank();

        let name = self.scan_directive_name()?;
        let tok = match &name[..] {
            b"YAML" => self.scan_version_directive_value(&start_mark)?,
            b"TAG" => self.scan_tag_directive_value(&start_mark)?,
            // XXX This should be a warning instead of an error
            _ => {
                // skip current line
                let line_len = self.src.skip_while_non_breakz();
                self.mark.pos += line_len;
                self.mark.col += line_len as u32;
                // XXX return an empty TagDirective token
                Token {
                    span: Span::new(start_mark, self.mark),
                    token_type: TokenType::TagDirective {
                        handle: Cow::default(),
                        prefix: Cow::default(),
                    },
                }
                // return Err(ScanError::new_str(start_mark,
                //     "while scanning a directive, found unknown directive name"))
            }
        };

        self.skip_ws_to_eol(SkipTabs::Yes, false)?;

        if is_break(self.src.peekz(0)) || self.src.peekz(0) == b'#' {
            // self.src.lookahead(2);
            self.skip_linebreak();
            Ok(tok)
        } else {
            Err(ErrorCode::new_str(
                start_mark,
                "while scanning a directive, did not find expected comment or line break",
            ))
        }
    }

    fn scan_plain_scalar2(&mut self) -> Result<Token<'input>, ErrorCode> {
        self.unroll_non_block_indents();
        let indent = self.indent + 1;
        let start_mark = self.mark;

        if self.flow_level > 0 && start_mark.col < indent {
            return Err(ErrorCode::new_str(
                start_mark,
                "invalid indentation in flow construct",
            ));
        }

        // SIMD-ified part

        self.src.reset_head_to_start();

        let plain_scan = dispatch!(
            self.simd_level,
            simd => Self::scan_plain_simd(
                simd,
                &mut self.src,
                &mut self.mark,
                &mut self.leading_whitespace,
                self.flow_level > 0,
            )
        );
        let end_marker = self.mark;
        match plain_scan {
            ScanningResult::Break(cow) => {
                return Ok(Token {
                    span: Span::new(start_mark, end_marker),
                    token_type: TokenType::Scalar {
                        scalar_type: ScalarType::Plain,
                        value: cow,
                    },
                });
            }
            _ => {}
        }

        self.src.reset_head_to_start();

        // TODO real error
        Err(ErrorCode::ExpectedNull)
    }

    const PLAIN_LOW_NIB: [u8; 16] = [2, 0, 0, 4, 0, 0, 0, 0, 0, 1, 9, 0, 0, 1, 0, 0];
    const PLAIN_HIGH_NIB: [u8; 16] = [1, 0, 6, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    const PLAIN_FLOW_LOW_NIB: [u8; 16] = [2, 0, 0, 4, 0, 0, 0, 0, 0, 1, 9, 16, 32, 17, 0, 0];
    const PLAIN_FLOW_HIGH_NIB: [u8; 16] = [1, 0, 38, 8, 0, 16, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0];

    // cases to test
    // what if `|        |#        |`
    // what if `|       :|         |`
    // - Should it trim?
    // - No borrow? Just modify the string? Yes. Just
    // - If it encounters a ` #` or `: ` or flow it should just return value
    // - If we encounter `\n` we continue.
    // Best return value?
    //  - Continue (Borrowed | Owned) - If we found `\n` ending
    //  - Error (ErrorCode) - Error parsing
    //  - Return (Borrowed | Owned) - If we found `: ` or ` #` during parsing
    #[inline(always)]
    fn scan_plain_simd<SIMD, SRC>(
        simd: SIMD,
        src: &mut SRC,
        mark: &mut Marker,
        leading_ws: &mut bool,
        in_flow: bool,
    ) -> ScanningResult<'input>
    where
        SIMD: Simd,
        SRC: Source<'input>,
    {
        let low_nib = if in_flow {
            SIMD::u8s::block_splat(u8x16::from_slice(simd, &Self::PLAIN_FLOW_LOW_NIB))
        } else {
            SIMD::u8s::block_splat(u8x16::from_slice(simd, &Self::PLAIN_LOW_NIB))
        };

        let high_nib = if in_flow {
            SIMD::u8s::block_splat(u8x16::from_slice(simd, &Self::PLAIN_FLOW_HIGH_NIB))
        } else {
            SIMD::u8s::block_splat(u8x16::from_slice(simd, &Self::PLAIN_HIGH_NIB))
        };

        let buffer: Vec<u8> = Vec::new();
        let zero_byte_len = SIMD::u8s::LEN - 1;
        let highest_bit_mask = 2u64 << zero_byte_len;

        let mut total_consumed = 0usize;
        let mut trimmed = 0;
        let mut prev_ws = *leading_ws as u64;
        let mut prev_colon = 0;
        'outer: while let Some(x) = src.get_chunked() {
            let chunks = x.chunks_exact(SIMD::u8s::LEN);
            for chunk in chunks {
                let simd_chunk = SIMD::u8s::from_slice(simd, chunk);

                let low_nibble = low_nib.swizzle_dyn_within_blocks(simd_chunk & 0x0F);
                let high_nibble = high_nib.swizzle_dyn_within_blocks((simd_chunk & 0x7F) >> 4);
                let swizzle = SIMD::u8s::from_bytes(low_nibble & high_nibble);

                let ws = (swizzle & 0x03).simd_eq(0).to_bitmask() | prev_ws;
                let colon = (swizzle & 0x08).simd_eq(0).to_bitmask() | prev_colon;
                // Get highest bit of the whitespace and move it to first.
                prev_ws = ((ws & highest_bit_mask) != 0) as u64;
                prev_colon = ((colon & highest_bit_mask) != 0) as u64;

                // ` #` comment start
                let comment_start = (swizzle & 0x04).simd_eq(0).to_bitmask() & (ws >> 1);
                // `: ` mapping
                let kv_mapping = colon & (ws << 1);
                // possible `,[]{}` flow structural
                let flow = (swizzle & 0x30).simd_eq(0).to_bitmask();
                // `newline`
                let nl = (swizzle & 0x20).simd_eq(0).to_bitmask();

                let ending = comment_start | kv_mapping | flow | nl;
                total_consumed += ending.trailing_zeros() as usize;
                trimmed += (comment_start | kv_mapping | flow).trailing_zeros() as usize;

                // ZZZZ: finish this
                if ending != 0 {
                    break 'outer;
                }
            }

            src.fill_buf_to_max()
        }

        if buffer.is_empty() {
            ScanningResult::Break(src.get_cow(trimmed))
        } else {
            ScanningResult::Continue(buffer)
        }
    }

    #[allow(clippy::too_many_lines, clippy::cast_possible_truncation)]
    fn scan_plain_scalar(&mut self) -> Result<Token<'input>, ErrorCode> {
        self.unroll_non_block_indents();
        let indent = self.indent + 1;
        let start_mark = self.mark;

        if self.flow_level > 0 && start_mark.col < indent {
            return Err(ErrorCode::new_str(
                start_mark,
                "invalid indentation in flow construct",
            ));
        }

        let mut string: Vec<u8> = Vec::with_capacity(32);
        let mut buf_whitespaces = Vec::new();
        let mut buf_leading_break = Vec::new();
        let mut buf_trailing_breaks = Vec::new();

        let mut end_mark = self.mark;

        loop {
            // Can't start plain scalar with `---` or `...`
            let next_is_document_indicator = self.src.next_is_document_indicator();
            if (self.leading_whitespace && next_is_document_indicator) || self.src.peekz(0) == b'#'
            {
                break;
            }

            // While in flow collection can't start with `-` followed by `,[]{}`
            if self.flow_level > 0 && self.src.peekz(0) == b'-' && is_flow(self.src.peekz(1)) {
                return Err(ErrorCode::new_str(
                    self.mark,
                    "plain scalar cannot start with '-' followed by ,[]{}",
                ));
            }

            if !is_blank_or_breakz(self.src.peekz(0))
                && self.src.next_can_be_plain_scalar(self.flow_level > 0)
            {
                if self.leading_whitespace {
                    if buf_leading_break.is_empty() {
                        string.extend_from_slice(&buf_leading_break);
                        string.extend_from_slice(&buf_trailing_breaks);
                        buf_trailing_breaks.clear();
                        buf_leading_break.clear();
                    } else {
                        if buf_trailing_breaks.is_empty() {
                            string.push(b' ');
                        } else {
                            string.extend_from_slice(&buf_trailing_breaks);
                            buf_trailing_breaks.clear();
                        }
                        buf_leading_break.clear();
                    }
                    self.leading_whitespace = false;
                } else if !buf_whitespaces.is_empty() {
                    string.extend_from_slice(&buf_whitespaces);
                    buf_whitespaces.clear();
                }

                // Add content non-blank characters to the scalar. The check above guarantees
                // that at least one byte is consumed.
                let n_chars = self.src.push_plain_run(self.flow_level > 0, &mut string);
                self.mark.pos += n_chars;
                self.mark.col += n_chars as u32;
                self.leading_whitespace = false;
                end_mark = self.mark;
            }

            // We may reach the end of a plain scalar if:
            //  - We reach eof
            //  - We reach ": "
            //  - We find a flow character in a flow context
            if !(is_blank(self.src.peekz(0)) || is_break(self.src.peekz(0))) {
                break;
            }

            // Process blank characters.
            while is_blank_or_break(self.src.peekz(0)) {
                if is_blank(self.src.peekz(0)) {
                    if !self.leading_whitespace {
                        buf_whitespaces.push(self.src.peek_checked(0).unwrap_or(b' '));
                        self.skip_blank();
                    } else if self.mark.col < indent && self.src.peekz(0) == b'\t' {
                        // Tabs in an indentation columns are allowed if and only if the line is
                        // empty. Skip to the end of the line.
                        self.skip_ws_to_eol(SkipTabs::Yes, false)?;
                        if !is_breakz(self.src.peekz(0)) {
                            return Err(ErrorCode::new_str(
                                start_mark,
                                "while scanning a plain scalar, found a tab",
                            ));
                        }
                    } else if self.src.peekz(0) == b' ' {
                        self.skip_spaces(usize::MAX);
                    } else {
                        self.skip_blank();
                    }
                } else {
                    // Check if it is a first line break
                    if self.leading_whitespace {
                        self.skip_linebreak();
                        buf_trailing_breaks.push(b'\n');
                    } else {
                        buf_whitespaces.clear();
                        self.skip_linebreak();
                        buf_leading_break.push(b'\n');
                        self.leading_whitespace = true;
                    }
                }
                // ? self.src.lookahead(2);
            }

            // check indentation level
            if self.flow_level == 0 && self.mark.col < indent {
                break;
            }
        }

        if self.leading_whitespace {
            self.simple_key_allowed = true;
        }

        if string.is_empty() {
            // `fetch_plain_scalar` must absolutely consume at least one byte. Otherwise,
            // `fetch_next_token` will never stop calling it. An empty plain scalar may happen with
            // erroneous inputs such as "{...".
            Err(ErrorCode::new_str(
                start_mark,
                "unexpected end of plain scalar",
            ))
        } else {
            Ok(Token {
                span: Span::new(start_mark, end_mark),
                token_type: TokenType::Scalar {
                    scalar_type: ScalarType::Plain,
                    value: unsafe { Cow::Owned(String::from_utf8_unchecked(string)) },
                },
            })
        }
    }

    #[allow(clippy::too_many_lines)]
    fn scan_flow_scalar(&mut self, single: bool) -> Result<Token<'input>, ErrorCode> {
        let start_mark = self.mark;

        let mut string = Vec::new();
        let mut leading_break = Vec::new();
        let mut trailing_breaks = Vec::new();
        let mut whitespaces = Vec::new();
        let mut leading_blanks;

        /* Eat the left quote. */
        self.skip_non_blank();

        loop {
            /* Check for a document indicator. */
            self.src.ensure_lookahead(4);

            if self.mark.col == 1 && self.src.next_is_document_indicator() {
                return Err(ErrorCode::new_str(
                    start_mark,
                    "while scanning a quoted scalar, found unexpected document indicator",
                ));
            }

            if self.src.peek_checked(0).is_none() {
                return Err(ErrorCode::new_str(
                    start_mark,
                    "while scanning a quoted scalar, found unexpected end of stream",
                ));
            }

            if self.mark.col < self.indent {
                return Err(ErrorCode::new_str(
                    start_mark,
                    "invalid indentation in quoted scalar",
                ));
            }

            leading_blanks = false;
            self.consume_flow_scalar_non_whitespace_chars(
                single,
                &mut string,
                &mut leading_blanks,
                &start_mark,
            )?;

            match self.src.peekz(0) {
                b'\'' if single => break,
                b'"' if !single => break,
                _ => {}
            }

            // Consume blank characters.
            while is_blank(self.src.peekz(0)) || is_break(self.src.peekz(0)) {
                if is_blank(self.src.peekz(0)) {
                    // Consume a space or a tab character.
                    if leading_blanks {
                        if self.src.peekz(0) == b'\t' && self.mark.col < self.indent {
                            return Err(ErrorCode::new_str(
                                self.mark,
                                "tab cannot be used as indentation",
                            ));
                        }
                        self.skip_blank();
                    } else {
                        whitespaces.push(self.src.peek_checked(0).unwrap_or(b' '));
                        self.skip_blank();
                    }
                } else {
                    // ? self.src.lookahead(2);
                    // Check if it is a first line break.
                    if leading_blanks {
                        self.read_break(&mut trailing_breaks);
                    } else {
                        whitespaces.clear();
                        self.read_break(&mut leading_break);
                        leading_blanks = true;
                    }
                }
            }

            // Join the whitespaces or fold line breaks.
            if leading_blanks {
                if leading_break.is_empty() {
                    string.extend_from_slice(&leading_break);
                    string.extend_from_slice(&trailing_breaks);
                    trailing_breaks.clear();
                    leading_break.clear();
                } else {
                    if trailing_breaks.is_empty() {
                        string.push(b' ');
                    } else {
                        string.extend_from_slice(&trailing_breaks);
                        trailing_breaks.clear();
                    }
                    leading_break.clear();
                }
            } else {
                string.extend_from_slice(&whitespaces);
                whitespaces.clear();
            }
        } // loop

        // Eat the right quote.
        self.skip_non_blank();
        // Ensure there is no invalid trailing content.
        self.skip_ws_to_eol(SkipTabs::Yes, false)?;

        match self.src.peekz(0) {
            // These can be encountered in flow sequences or mappings.
            b',' | b'}' | b']' if self.flow_level > 0 => {}
            // An end-of-line / end-of-stream is fine. No trailing content.
            c if is_breakz(c) => {}
            // ':' can be encountered if our scalar is a key.
            // Outside of flow contexts, keys cannot span multiple lines
            b':' if self.flow_level == 0 && start_mark.line == self.mark.line => {}
            // Inside a flow context, this is allowed.
            b':' if self.flow_level > 0 => {}
            #[cfg(feature = "comment")]
            b'#' => {
                let comment = self.scan_comment();
                self.tokens.push_back(comment);
            }
            _ => {
                return Err(ErrorCode::new_str(
                    self.mark,
                    "invalid trailing content after double-quoted scalar",
                ));
            }
        }

        let style = if single {
            ScalarType::SingleQuote
        } else {
            ScalarType::DoubleQuote
        };
        Ok(Token {
            span: Span::new(start_mark, self.mark),
            token_type: TokenType::Scalar {
                scalar_type: style,
                value: unsafe { Cow::Owned(String::from_utf8_unchecked(string)) },
            },
        })
    }

    #[allow(clippy::cast_possible_truncation, clippy::too_many_lines)]
    fn scan_block_scalar(&mut self, literal: bool) -> Result<(), ErrorCode> {
        let start_mark = self.mark;
        let mut chomping = ChompIndicator::Clip;
        let mut increment: usize = 0;
        let mut indent: u32 = 0;
        let mut trailing_blank: bool;
        let mut leading_blank: bool = false;
        let scalar_type = if literal {
            ScalarType::Literal
        } else {
            ScalarType::Folded
        };

        let mut string = Vec::<u8>::new();
        let mut leading_break = Vec::<u8>::new();
        let mut trailing_breaks = Vec::<u8>::new();
        let mut chomping_break = Vec::<u8>::new();

        // skip '|' or '>'
        self.skip_non_blank();
        self.unroll_non_block_indents();

        if self.src.peekz(0) == b'+' || self.src.peekz(0) == b'-' {
            if self.src.peekz(0) == b'+' {
                chomping = ChompIndicator::Keep;
            } else {
                chomping = ChompIndicator::Strip;
            }
            self.skip_non_blank();
            // ? self.src.lookahead(1);
            if self.src.peekz(0).is_ascii_digit() {
                if self.src.peekz(0) == b'0' {
                    return Err(ErrorCode::new_str(
                        start_mark,
                        "while scanning a block scalar, found an indentation indicator equal to 0",
                    ));
                }
                increment = (self.src.peekz(0) - b'0') as usize;
                self.skip_non_blank();
            }
        } else if self.src.peekz(0).is_ascii_digit() {
            if self.src.peekz(0) == b'0' {
                return Err(ErrorCode::new_str(
                    start_mark,
                    "while scanning a block scalar, found an indentation indicator equal to 0",
                ));
            }

            increment = (self.src.peekz(0) - b'0') as usize;
            self.skip_non_blank();

            if self.src.peekz(0) == b'+' || self.src.peekz(0) == b'-' {
                if self.src.peekz(0) == b'+' {
                    chomping = ChompIndicator::Keep;
                } else {
                    chomping = ChompIndicator::Strip;
                }
                self.skip_non_blank();
            }
        }

        self.skip_ws_to_eol(SkipTabs::Yes, false)?;
        #[cfg(feature = "comment")]
        if self.src.peekz(0) == b'#' {
            let comment = self.scan_comment();
            self.tokens.push_back(comment);
        }

        // Check if we are at the end of the line.
        if !is_breakz(self.src.peekz(0)) {
            return Err(ErrorCode::new_str(
                start_mark,
                "while scanning a block scalar, did not find expected comment or line break",
            ));
        }

        if is_break(self.src.peekz(0)) {
            self.src.ensure_lookahead(2);
            self.read_break(&mut chomping_break);
        }

        if self.src.peekz(0) == b'\t' {
            return Err(ErrorCode::new_str(
                start_mark,
                "a block scalar content cannot start with a tab",
            ));
        }

        if increment > 0 {
            indent = if self.indent >= 1 {
                self.indent + increment as u32
            } else {
                increment as u32
            }
        }

        // Scan the leading line breaks and determine the indentation level if needed.
        if indent == 0 {
            self.skip_block_scalar_first_line_indent(&mut indent, &mut trailing_breaks);
        } else {
            self.skip_block_scalar_indent(indent, &mut trailing_breaks);
        }

        // We have an end-of-stream with no content, e.g.:
        // ```yaml
        // - |+
        // ```
        if self.src.peek_checked(0).is_none() {
            let contents = match chomping {
                // We strip trailing linebreaks. Nothing remain.
                ChompIndicator::Strip => Vec::new(),
                // There was no newline after the chomping indicator.
                _ if self.mark.line == start_mark.line => Vec::new(),
                // We clip lines, and there was a newline after the chomping indicator.
                // All other breaks are ignored.
                ChompIndicator::Clip => chomping_break,
                // We keep lines. There was a newline after the chomping indicator but nothing
                // else.
                ChompIndicator::Keep if trailing_breaks.is_empty() => chomping_break,
                // Otherwise, the newline after chomping is ignored.
                ChompIndicator::Keep => trailing_breaks,
            };
            self.tokens.push_back(Token {
                span: self.get_span(start_mark),
                token_type: TokenType::Scalar {
                    scalar_type,
                    value: unsafe { Cow::Owned(String::from_utf8_unchecked(contents)) },
                },
            });
            return Ok(());
        }

        if self.mark.col < indent && self.mark.col > self.indent {
            return Err(ErrorCode::new_str(
                self.mark,
                "wrongly indented line in block scalar",
            ));
        }

        let start_mark = self.mark;
        while self.mark.col == indent && self.src.peek_checked(0).is_some() {
            if indent == 1 {
                // self.src.lookahead(4);
                if self.next_is_document_end() {
                    break;
                }
            }

            // We are at the first content character of a content line.
            trailing_blank = is_blank(self.src.peekz(0));
            if !literal && !leading_break.is_empty() && !leading_blank && !trailing_blank {
                string.extend_from_slice(&trailing_breaks);
                if trailing_breaks.is_empty() {
                    string.push(b' ');
                }
            } else {
                string.extend_from_slice(&leading_break);
                string.extend_from_slice(&trailing_breaks);
            }

            leading_break.clear();
            trailing_breaks.clear();

            leading_blank = is_blank(self.src.peekz(0));

            self.scan_block_scalar_content_line(&mut string);

            // break on EOF

            if self.src.peek_checked(0).is_none() {
                break;
            }

            self.read_break(&mut leading_break);

            // Eat the following indentation spaces and line breaks.
            self.skip_block_scalar_indent(indent, &mut trailing_breaks);
        }

        // Chomp the tail.
        if chomping != ChompIndicator::Strip {
            string.extend_from_slice(&leading_break);
            // If we had reached an eof but the last character wasn't an end-of-line, check if the
            // last line was indented at least as the rest of the scalar, then we need to consider
            // there is a newline.
            let is_greater_col = self.mark.col > indent.max(1);
            if self.src.peek_checked(0).is_none() && is_greater_col {
                string.push(b'\n');
            }
        }

        if chomping == ChompIndicator::Keep {
            string.extend_from_slice(&trailing_breaks);
        }
        self.tokens.push_back(Token {
            span: Span::new(start_mark, self.mark),
            token_type: TokenType::Scalar {
                scalar_type,
                value: Cow::Owned(unsafe { String::from_utf8_unchecked(string) }),
            },
        });
        Ok(())
    }

    #[allow(clippy::cast_possible_truncation)]
    fn scan_block_scalar_content_line(&mut self, string: &mut Vec<u8>) {
        // Read the contents of the line until either eof or a linebreak. We may technically skip
        // non-blank characters, but the only distinction is to determine what is leading
        // whitespace, and `self.leading_whitespace` isn't read until the end of the line, where
        // it will be reset.
        let start_len = string.len();
        self.src.push_non_breakz_chr(string);

        // We need to manually update our position; we haven't called a `skip` function.
        let n_chars = string.len() - start_len;
        self.mark.col += n_chars as u32;
        self.mark.pos += n_chars;
    }

    fn scan_anchor(&mut self, alias: bool) -> Result<Token<'input>, ErrorCode> {
        let mut string = Vec::new();
        let start_mark = self.mark;

        self.skip_non_blank();
        while is_anchor_char(self.src.peekz(0)) {
            string.push(self.src.peekz(0));
            self.skip_non_blank();
        }

        if string.is_empty() {
            return Err(ErrorCode::new_str(
                start_mark,
                "while scanning an anchor or alias, did not find expected alphabetic or numeric character",
            ));
        }

        let tok = if alias {
            TokenType::Alias(Cow::Owned(unsafe { String::from_utf8_unchecked(string) }))
        } else {
            TokenType::Anchor(Cow::Owned(unsafe { String::from_utf8_unchecked(string) }))
        };
        Ok(Token {
            span: Span::new(start_mark, self.mark),
            token_type: tok,
        })
    }

    fn scan_tag(&mut self) -> Result<Token<'input>, ErrorCode> {
        let start_mark = self.mark;
        let mut handle = Vec::new();
        let mut suffix;

        // Check if the tag is in the canonical form (verbatim).

        if self.src.peekz(1) == b'<' {
            suffix = self.scan_verbatim_tag(&start_mark)?;
        } else {
            // The tag has either the '!suffix' or the '!handle!suffix'
            handle = self.scan_tag_handle(false, &start_mark)?;
            // Check if it is, indeed, handle.
            if handle.len() >= 2 && handle.starts_with(b"!") && handle.ends_with(b"!") {
                // A tag handle starting with "!!" is a secondary tag handle.
                let is_secondary_handle = handle == b"!!";
                suffix = self.scan_tag_shorthand_suffix(
                    false,
                    is_secondary_handle,
                    b"".as_ref(),
                    &start_mark,
                )?;
            } else {
                suffix = self.scan_tag_shorthand_suffix(false, false, &handle, &start_mark)?;

                handle = b"!".to_vec();
                // A special case: the '!' tag.  Set the handle to '' and the
                // suffix to '!'.
                if suffix.is_empty() {
                    handle.clear();
                    suffix.push(b'!');
                }
            }
        }

        if is_blank_or_breakz(self.src.peekz(0))
            || (self.flow_level > 0 && is_flow(self.src.peekz(0)))
        {
            // XXX: ex 7.2, an empty scalar can follow a secondary tag
            Ok(Token {
                span: Span::new(start_mark, self.mark),
                // SAFETY: handle and prefix must contain valid Vec<u8>
                token_type: unsafe { TokenType::new_tag_unchecked(handle, suffix) },
            })
        } else {
            Err(ErrorCode::new_str(
                start_mark,
                "while scanning a tag, did not find expected whitespace or line break",
            ))
        }
    }

    fn scan_verbatim_tag(&mut self, start_mark: &Marker) -> Result<Vec<u8>, ErrorCode> {
        // Eat `!<`
        self.skip_non_blank();
        self.skip_non_blank();

        let mut string = Vec::new();
        while is_uri_char(self.src.peekz(0)) {
            self.uri_scans_or_non_blank(&mut string, start_mark)?;
        }

        if self.src.peekz(0) != b'>' {
            return Err(ErrorCode::new_str(
                *start_mark,
                "while scanning a verbatim tag, did not find the expected '>'",
            ));
        }
        self.skip_non_blank();

        Ok(string)
    }

    #[allow(clippy::cast_possible_truncation)]
    fn scan_tag_handle(&mut self, directive: bool, mark: &Marker) -> Result<Vec<u8>, ErrorCode> {
        let mut string = Vec::new();
        if self.src.peekz(0) != b'!' {
            return Err(ErrorCode::new_str(
                *mark,
                "while scanning a tag, did not find expected '!'",
            ));
        }

        string.push(b'!');
        self.skip_non_blank();

        let n_chars = self.src.fetch_while_is_alpha(&mut string);
        self.mark.pos += n_chars;
        self.mark.col += n_chars as u32;

        // Check if the trailing character is '!' and copy it.
        if self.src.peekz(0) == b'!' {
            string.push(b'!');
            self.skip_non_blank();
        } else if directive && string != b"!" {
            // It's either the '!' tag or not really a tag handle.  If it's a %TAG
            // directive, it's an error.  If it's a tag token, it must be a part of
            // URI.
            return Err(ErrorCode::new_str(
                *mark,
                "while parsing a tag directive, did not find expected '!'",
            ));
        }
        Ok(string)
    }

    fn scan_tag_shorthand_suffix(
        &mut self,
        _directive: bool,
        _is_secondary: bool,
        head: &[u8],
        mark: &Marker,
    ) -> Result<Vec<u8>, ErrorCode> {
        let mut length = head.len();
        let mut string = Vec::new();

        // Copy the head if needed.
        // Note that we don't copy the leading '!' character.
        if length > 1 {
            string.extend_from_slice(&head[1..]);
        }

        while is_tag_char(self.src.peekz(0)) {
            // Check if it is a URI-escape sequence.
            if self.src.peekz(0) == b'%' {
                string.extend_from_slice(&self.scan_uri_escapes(mark)?);
            } else {
                string.push(self.src.peek_checked(0).unwrap_or(b' '));
                self.skip_non_blank();
            }

            length += 1;
        }

        if length == 0 {
            return Err(ErrorCode::new_str(
                *mark,
                "while parsing a tag, did not find expected tag URI",
            ));
        }

        Ok(string)
    }

    fn skip_block_scalar_first_line_indent(&mut self, indent: &mut u32, breaks: &mut Vec<u8>) {
        let mut max_indent = 0;
        loop {
            // Consume all spaces. Tabs cannot be used as indentation.
            self.skip_spaces(usize::MAX);

            if self.mark.col > max_indent {
                max_indent = self.mark.col;
            }

            if is_break(self.src.peekz(0)) {
                // If our current line is empty, skip over the break and continue looping.
                self.src.ensure_lookahead(2);
                self.read_break(breaks);
            } else {
                // Otherwise, we have a content line. Return control.
                break;
            }
        }

        // In case a YAML looks like:
        // ```yaml
        // |
        // foo
        // bar
        // ```
        // We need to set the indent to 0 and not 1. In all other cases, the indent must be at
        // least 1. When in the above examples, `self.indent` will be set to -1.
        *indent = max_indent.max(self.indent + 1);
        if self.indent > 0 {
            *indent = (*indent).max(1);
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    fn skip_spaces(&mut self, max: usize) {
        let n_chars = self.src.skip_spaces(max);

        self.mark.pos += n_chars;
        self.mark.col += n_chars as u32;
    }

    /// Skip the block scalar indentation and empty lines.
    fn skip_block_scalar_indent(&mut self, indent: u32, breaks: &mut Vec<u8>) {
        loop {
            // Consume spaces up to our indent. Tabs cannot be used as indentation.
            self.skip_spaces(indent.saturating_sub(self.mark.col) as usize);

            // If our current line is empty, skip over the break and continue looping.
            if is_break(self.src.peekz(0)) {
                self.read_break(breaks);
            } else {
                // Otherwise, we have a content line. Return control.
                break;
            }
        }
    }

    #[inline]
    fn read_break(&mut self, s: &mut Vec<u8>) {
        self.skip_linebreak();
        s.push(b'\n');
    }

    fn consume_flow_scalar_non_whitespace_chars(
        &mut self,
        single: bool,
        string: &mut Vec<u8>,
        leading_blanks: &mut bool,
        start_mark: &Marker,
    ) -> Result<(), ErrorCode> {
        while !is_blank_or_breakz(self.src.peekz(0)) {
            match self.src.peekz(0) {
                // Check for an escaped single quote.
                b'\'' if self.src.peekz(1) == b'\'' && single => {
                    string.push(b'\'');
                    self.skip_n_non_blank(2);
                }
                // Check for the right quote.
                b'\'' if single => break,
                b'"' if !single => break,
                // Check for an escaped line break.
                b'\\' if !single && is_break(self.src.peekz(1)) => {
                    self.skip_non_blank();
                    self.skip_linebreak();
                    *leading_blanks = true;
                    break;
                }
                // Check for an escape sequence.
                b'\\' if !single => {
                    let chr = self.resolve_flow_scalar_escape_sequence(start_mark)?;
                    string.extend_from_slice(chr.to_string().as_bytes());
                }
                c => {
                    string.push(c);
                    self.skip_non_blank();
                }
            }
        }
        Ok(())
    }

    /// Escape the sequence we encounter in a flow scalar.
    ///
    /// `self.input.peek()` must point to the `\` starting the escape sequence.
    ///
    /// # Errors
    /// Return an error if an invalid escape sequence is found.
    fn resolve_flow_scalar_escape_sequence(
        &mut self,
        start_mark: &Marker,
    ) -> Result<char, ErrorCode> {
        let mut code_length = 0usize;
        let mut ret = '\0';

        match self.src.peekz(1) {
            b'0' => ret = '\0',
            b'a' => ret = '\x07',
            b'b' => ret = '\x08',
            b't' | b'\t' => ret = '\t',
            b'n' => ret = '\n',
            b'v' => ret = '\x0b',
            b'f' => ret = '\x0c',
            b'r' => ret = '\x0d',
            b'e' => ret = '\x1b',
            b' ' => ret = '\x20',
            b'"' => ret = '"',
            b'/' => ret = '/',
            b'\\' => ret = '\\',
            // Unicode next line (#x85)
            b'N' => ret = char::from_u32(0x85).unwrap(),
            // Unicode non-breaking space (#xA0)
            b'_' => ret = char::from_u32(0xA0).unwrap(),
            // Unicode line separator (#x2028)
            b'L' => ret = char::from_u32(0x2028).unwrap(),
            // Unicode paragraph separator (#x2029)
            b'P' => ret = char::from_u32(0x2029).unwrap(),
            b'x' => code_length = 2,
            b'u' => code_length = 4,
            b'U' => code_length = 8,
            _ => {
                return Err(ErrorCode::new_str(
                    *start_mark,
                    "while parsing a quoted scalar, found unknown escape character",
                ));
            }
        }
        self.skip_n_non_blank(2);

        // Consume an arbitrary escape code.
        if code_length > 0 {
            let mut value = 0u32;
            for i in 0..code_length {
                let c = self.src.peekz(i);
                if !c.is_ascii_hexdigit() {
                    return Err(ErrorCode::new_str(
                        *start_mark,
                        "while parsing a quoted scalar, did not find expected hexadecimal number",
                    ));
                }
                value = (value << 4) + as_hex(c);
            }

            let Some(ch) = char::from_u32(value) else {
                return Err(ErrorCode::new_str(
                    *start_mark,
                    "while parsing a quoted scalar, found invalid Unicode character escape code",
                ));
            };
            ret = ch;

            self.skip_n_non_blank(code_length);
        }
        Ok(ret)
    }

    fn unroll_indent(&mut self, col: u32) {
        if self.flow_level > 0 {
            return;
        }

        while self.indent > col {
            // TODO: avoid unwrap
            let indent = self.indents.pop().unwrap();
            self.indent = indent.indent;
            if indent.needs_block_end {
                let span = Span::empty(self.mark);
                self.tokens.push_back(Token {
                    span,
                    token_type: TokenType::BlockEnd,
                });
            }
        }
    }

    fn roll_indent(
        &mut self,
        col: u32,
        number: Option<usize>,
        token_type: TokenType<'input>,
        mark: Marker,
    ) {
        if self.flow_level > 0 {
            return;
        }

        if self.indent <= col
            && let Some(indent) = self.indents.last()
            && !indent.needs_block_end
        {
            self.indent = indent.indent;
            self.indents.pop();
        }

        if self.indent < col {
            self.indents.push(Indent {
                indent: self.indent,
                needs_block_end: true,
            });
            self.indent = col;
            let span = Span::empty(mark);
            match number {
                Some(n) => self.insert_token(n - self.tokens_parsed, Token { span, token_type }),
                None => self.tokens.push_back(Token { span, token_type }),
            }
        }
    }

    fn roll_one_col_indent(&mut self) {
        if self.flow_level == 0 && self.indents.last().is_some_and(|x| x.needs_block_end) {
            self.indents.push(Indent {
                indent: self.indent,
                needs_block_end: false,
            });
            self.indent += 1;
        }
    }

    fn unroll_non_block_indents(&mut self) {
        while let Some(indent) = self.indents.last() {
            if indent.needs_block_end {
                break;
            }
            self.indent = indent.indent;
            self.indents.pop();
        }
    }

    fn insert_token(&mut self, pos: usize, token: Token<'input>) {
        let old_len = self.tokens.len();
        assert!(pos <= old_len);
        self.tokens.insert(pos, token);
    }

    fn increase_flow_level(&mut self) -> ScanResult {
        self.simple_keys.push(SimpleKey::new(Marker {
            pos: 0,
            col: 0,
            line: 0,
        }));
        self.flow_level = self
            .flow_level
            .checked_add(1)
            .ok_or_else(|| ErrorCode::new_str(self.mark, "recursion limit exceeded"))?;
        Ok(())
    }

    fn decrease_flow_level(&mut self) {
        if self.flow_level > 0 {
            self.flow_level -= 1;
            self.simple_keys.pop().unwrap();
        }
    }

    fn stale_simple_keys(&mut self) -> ScanResult {
        for sk in &mut self.simple_keys {
            if sk.possible
                // If not in a flow construct, simple keys cannot span multiple lines.
                && self.flow_level == 0
                    && (sk.mark.line < self.mark.line || sk.mark.pos + 1024 < self.mark.pos)
            {
                if sk.required {
                    return Err(ErrorCode::new_str(self.mark, "simple key expect ':'"));
                }
                sk.possible = false;
            }
        }
        Ok(())
    }

    fn remove_simple_key(&mut self) -> ScanResult {
        let last = self.simple_keys.last_mut().unwrap();
        if last.possible && last.required {
            return Err(ErrorCode::new_str(self.mark, "simple key expected"));
        }

        last.possible = false;
        Ok(())
    }

    fn save_simple_key(&mut self) {
        if self.simple_key_allowed {
            let required = self.flow_level == 0
                && self.indent == self.mark.col
                && self.indents.last().is_some_and(|x| x.needs_block_end);

            let sk = SimpleKey {
                mark: self.mark,
                required,
                possible: true,
                token_number: self.tokens_parsed + self.tokens.len(),
            };

            self.simple_keys.pop();
            self.simple_keys.push(sk);
        }
    }

    fn scan_uri_escapes(&mut self, mark: &Marker) -> Result<Vec<u8>, ErrorCode> {
        let mut width = 0usize;
        let mut code = 0u32;
        loop {
            self.src.ensure_lookahead(3);

            let c = self.src.peekz(1);
            let nc = self.src.peekz(2);

            if !(self.src.peekz(0) == b'%' && c.is_ascii_hexdigit() && nc.is_ascii_hexdigit()) {
                return Err(ErrorCode::new_str(
                    *mark,
                    "while parsing a tag, found an invalid escape sequence",
                ));
            }

            let byte = (as_hex(c) << 4) + as_hex(nc);
            if width == 0 {
                width = match byte {
                    _ if byte & 0x80 == 0x00 => 1,
                    _ if byte & 0xE0 == 0xC0 => 2,
                    _ if byte & 0xF0 == 0xE0 => 3,
                    _ if byte & 0xF8 == 0xF0 => 4,
                    _ => {
                        return Err(ErrorCode::new_str(
                            *mark,
                            "while parsing a tag, found an incorrect leading UTF-8 byte",
                        ));
                    }
                };
                code = byte;
            } else {
                if byte & 0xc0 != 0x80 {
                    return Err(ErrorCode::new_str(
                        *mark,
                        "while parsing a tag, found an incorrect trailing UTF-8 byte",
                    ));
                }
                code = (code << 8) + byte;
            }

            self.skip_n_non_blank(3);

            width -= 1;
            if width == 0 {
                break;
            }
        }

        match char::from_u32(code) {
            Some(ch) => Ok(ch.to_string().as_bytes().to_vec()),
            None => Err(ErrorCode::new_str(
                *mark,
                "while parsing a tag, found an invalid UTF-8 codepoint",
            )),
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    fn scan_directive_name(&mut self) -> Result<Vec<u8>, ErrorCode> {
        let start_mark = self.mark;
        let mut string = Vec::new();

        let n_chars = self.src.fetch_while_is_alpha(&mut string);
        self.mark.pos += n_chars;
        self.mark.col += n_chars as u32;

        if string.is_empty() {
            return Err(ErrorCode::new_str(
                start_mark,
                "while scanning a directive, could not find expected directive name",
            ));
        }

        if !is_blank_or_break(self.src.peekz(0)) {
            return Err(ErrorCode::new_str(
                start_mark,
                "while scanning a directive, found unexpected non-alphabetical character",
            ));
        }

        Ok(string)
    }

    #[allow(clippy::cast_possible_truncation)]
    fn scan_version_directive_value(
        &mut self,
        marker: &Marker,
    ) -> Result<Token<'input>, ErrorCode> {
        let n_blanks = self.src.skip_while_blank();
        self.mark.pos += n_blanks;
        self.mark.col += n_blanks as u32;

        let major = self.scan_version_directive_number(marker)?;

        if self.src.peekz(0) != b'.' {
            return Err(ErrorCode::new_str(
                *marker,
                "while scanning a YAML directive, did not find expected digit or '.' character",
            ));
        }
        self.skip_non_blank();

        let minor = self.scan_version_directive_number(marker)?;

        Ok(Token {
            span: Span::new(*marker, self.mark),
            token_type: TokenType::VersionDirective { major, minor },
        })
    }

    #[allow(clippy::cast_possible_truncation)]
    fn scan_tag_directive_value(&mut self, mark: &Marker) -> Result<Token<'input>, ErrorCode> {
        let n_blanks = self.src.skip_while_blank();
        self.mark.pos += n_blanks;
        self.mark.col += n_blanks as u32;

        let handle = String::from_utf8(self.scan_tag_handle(true, mark)?)
            .map_err(|_| ErrorCode::new_str(*mark, "Error decoding tag handle as UTF-8"))?
            .into();

        let n_blanks = self.src.skip_while_blank();
        self.mark.pos += n_blanks;
        self.mark.col += n_blanks as u32;

        let prefix = String::from_utf8(self.scan_tag_prefix(mark)?)
            .map_err(|_| ErrorCode::new_str(*mark, "Error decoding tag prefix as UTF-8"))?
            .into();

        if is_blank_or_break(self.src.peekz(0)) {
            Ok(Token {
                span: Span::new(*mark, self.mark),
                // SAFETY: handle and prefix must not contain invalid UTF8
                token_type: TokenType::TagDirective { prefix, handle },
            })
        } else {
            Err(ErrorCode::new_str(
                *mark,
                "while scanning TAG, did not find expected whitespace or line break",
            ))
        }
    }

    fn scan_version_directive_number(&mut self, mark: &Marker) -> Result<u8, ErrorCode> {
        let mut val = 0;
        let mut length = 0usize;
        while self.src.peekz(0).is_ascii_digit() {
            let digit = self.src.peekz(0) - b'0';
            if length + 1 > 9 {
                return Err(ErrorCode::new_str(
                    *mark,
                    "while scanning a YAML directive, found extremely long version number",
                ));
            }
            length += 1;
            val = val * 10 + digit;
            self.skip_non_blank();
        }

        if length == 0 {
            return Err(ErrorCode::new_str(
                *mark,
                "while scanning a YAML directive, did not find expected version number",
            ));
        }

        Ok(val)
    }

    #[inline]
    fn uri_scans_or_non_blank(
        &mut self,
        string: &mut Vec<u8>,
        start_mark: &Marker,
    ) -> Result<(), ErrorCode> {
        match self.src.peek_checked(0) {
            Some(b'%') => string.extend_from_slice(&self.scan_uri_escapes(start_mark)?),
            Some(pek) => {
                string.push(pek);
                self.skip_non_blank();
            }
            None => {
                self.skip_non_blank();
            }
        }

        Ok(())
    }

    fn scan_tag_prefix(&mut self, start_mark: &Marker) -> Result<Vec<u8>, ErrorCode> {
        let mut string = Vec::new();

        if self.src.peekz(0) == b'!' {
            // If we have a local tag, insert and skip `!`.
            string.push(b'!');
            self.skip_non_blank();
        } else if !is_tag_char(self.src.peekz(0)) {
            // Otherwise, check if the first global tag character is valid.
            return Err(ErrorCode::new_str(
                *start_mark,
                "invalid global tag character",
            ));
        } else {
            self.uri_scans_or_non_blank(&mut string, start_mark)?;
        }

        while is_uri_char(self.src.peekz(0)) {
            self.uri_scans_or_non_blank(&mut string, start_mark)?;
        }

        Ok(string)
    }

    #[cfg(feature = "comment")]
    #[allow(clippy::cast_possible_truncation)]
    fn scan_comment(&mut self) -> Token<'input> {
        let start = self.mark;
        let mut string = Vec::with_capacity(100);
        self.src.skip_and_accumulate_to_eol(&mut string);
        self.mark.pos += string.len();
        self.mark.col += string.len() as u32;

        Token {
            span: Span::new(start, self.mark),
            token_type: TokenType::Comment(Cow::Owned(unsafe {
                String::from_utf8_unchecked(string)
            })),
        }
    }
}

impl<'input, S: Source<'input>> Iterator for YamScanner<'input, S> {
    type Item = Token<'input>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.error.is_some() || self.stream_end_reached {
            return None;
        }
        match self.next_token() {
            Ok(tok) => Some(tok),
            Err(e) => {
                self.error = Some(e);
                None
            }
        }
    }
}
