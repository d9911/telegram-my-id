//! Layers, from the inside out: `domain` → `application` → `infrastructure` and `presentation`.
//! `bootstrap` connects them into a running bot.
pub mod application;
pub mod bootstrap;
pub mod domain;
pub mod infrastructure;
pub mod locales;
pub mod presentation;
pub mod shared;
