//! Traits [`Future`], [`Stream`], [`AsyncRead`], [`AsyncWrite`], [`AsyncBufRead`],
//! [`AsyncSeek`], and their extensions.
//!
//! # Examples
//!
//! ```
//! use smol::prelude::*;
//! ```

// Define our own prelude module instead of re-exporting from futures-lite,
// because rustdoc issue: https://github.com/smol-rs/smol/issues/354

#[doc(no_inline)]
pub use crate::{
    future::{Future, FutureExt},
    stream::{Stream, StreamExt},
};

#[doc(no_inline)]
pub use crate::{
    io::{AsyncBufRead, AsyncBufReadExt},
    io::{AsyncRead, AsyncReadExt},
    io::{AsyncSeek, AsyncSeekExt},
    io::{AsyncWrite, AsyncWriteExt},
};
