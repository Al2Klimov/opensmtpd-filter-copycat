#![allow(
    non_upper_case_globals,
    non_camel_case_types,
    non_snake_case,
    dead_code
)]
#![allow(unnecessary_transmutes, clippy::all)]

mod sys {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

use std::ffi::{CStr, c_void};
use std::ptr::{null, null_mut};
use std::sync::Once;

/// Returns the display names of the From header (GMime), or None if the eMail is malformed.
pub(crate) fn sender_names(mail: &[u8]) -> Option<Vec<Vec<u8>>> {
    static INIT: Once = Once::new();

    unsafe {
        INIT.call_once(|| sys::g_mime_init());

        let stream = sys::g_mime_stream_mem_new_with_buffer(mail.as_ptr() as *const _, mail.len());
        let parser = sys::g_mime_parser_new_with_stream(stream);
        let message = sys::g_mime_parser_construct_message(parser, null_mut());

        let result = if message.is_null() {
            None
        } else {
            let mut names = Vec::new();
            let from = sys::g_mime_message_get_from(message);

            if !from.is_null() {
                for i in 0..sys::internet_address_list_length(from) {
                    let addr = sys::internet_address_list_get_address(from, i);
                    let name = if addr.is_null() {
                        null()
                    } else {
                        sys::internet_address_get_name(addr)
                    };

                    if !name.is_null() {
                        names.push(CStr::from_ptr(name).to_bytes().to_vec());
                    }
                }
            }

            sys::g_object_unref(message as *mut c_void);
            Some(names)
        };

        sys::g_object_unref(parser as *mut c_void);
        sys::g_object_unref(stream as *mut c_void);

        result
    }
}

/// A compiled PCRE2 regex matching the given literal between (Unicode) word boundaries.
pub(crate) struct WordRegex(*mut sys::pcre2_code_8);

impl WordRegex {
    pub(crate) fn new(literal: &[u8]) -> Result<Self, String> {
        let mut pattern = b"\\b".to_vec();

        for &b in literal {
            if !b.is_ascii_alphanumeric() && b.is_ascii() {
                pattern.push(b'\\');
            }

            pattern.push(b);
        }

        pattern.extend_from_slice(b"\\b");

        let mut code = 0;
        let mut offset = 0;

        let rgx = unsafe {
            sys::pcre2_compile_8(
                pattern.as_ptr(),
                pattern.len(),
                sys::PCRE2_UTF | sys::PCRE2_UCP,
                &mut code,
                &mut offset,
                null_mut(),
            )
        };

        if rgx.is_null() {
            let mut buf = [0u8; 256];
            let len = unsafe { sys::pcre2_get_error_message_8(code, buf.as_mut_ptr(), buf.len()) };

            Err(match len {
                len if len >= 0 => String::from_utf8_lossy(&buf[..len as usize]).into_owned(),
                _ => format!("PCRE2 error {}", code),
            })
        } else {
            Ok(Self(rgx))
        }
    }

    pub(crate) fn is_match(&self, subject: &[u8]) -> bool {
        unsafe {
            let data = sys::pcre2_match_data_create_from_pattern_8(self.0, null_mut());
            let rc = sys::pcre2_match_8(
                self.0,
                subject.as_ptr(),
                subject.len(),
                0,
                0,
                data,
                null_mut(),
            );

            sys::pcre2_match_data_free_8(data);

            rc >= 0
        }
    }
}

impl Drop for WordRegex {
    fn drop(&mut self) {
        unsafe { sys::pcre2_code_free_8(self.0) }
    }
}
