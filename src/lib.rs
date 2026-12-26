//#![no_std]
#![deny(unsafe_code)]

#[macro_use]
extern crate alloc;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use core::cmp;
use core::cmp::Ordering;

//extern crate tinyvec;
//use tinyvec::TinyVec;

//use core::fmt::Display;
#[cfg(feature = "unicode-normalization")]
use unicode_normalization::UnicodeNormalization;

pub use crate::tables::*;
mod tables;

const MACRON_AND_SMOOTH: u32 = HGK_MACRON | HGK_SMOOTH;
const MACRON_AND_SMOOTH_AND_ACUTE: u32 = HGK_MACRON | HGK_SMOOTH | HGK_ACUTE;
const MACRON_AND_SMOOTH_AND_GRAVE: u32 = HGK_MACRON | HGK_SMOOTH | HGK_GRAVE;
const MACRON_AND_ROUGH: u32 = HGK_MACRON | HGK_ROUGH;
const MACRON_AND_ROUGH_AND_ACUTE: u32 = HGK_MACRON | HGK_ROUGH | HGK_ACUTE;
const MACRON_AND_ROUGH_AND_GRAVE: u32 = HGK_MACRON | HGK_ROUGH | HGK_GRAVE;
const MACRON_AND_ACUTE: u32 = HGK_MACRON | HGK_ACUTE;
const MACRON_AND_GRAVE: u32 = HGK_MACRON | HGK_GRAVE;

const BREVE_AND_SMOOTH: u32 = HGK_BREVE | HGK_SMOOTH;
const BREVE_AND_SMOOTH_AND_ACUTE: u32 = HGK_BREVE | HGK_SMOOTH | HGK_ACUTE;
const BREVE_AND_SMOOTH_AND_GRAVE: u32 = HGK_BREVE | HGK_SMOOTH | HGK_GRAVE;
const BREVE_AND_ROUGH: u32 = HGK_BREVE | HGK_ROUGH;
const BREVE_AND_ROUGH_AND_ACUTE: u32 = HGK_BREVE | HGK_ROUGH | HGK_ACUTE;
const BREVE_AND_ROUGH_AND_GRAVE: u32 = HGK_BREVE | HGK_ROUGH | HGK_GRAVE;
const BREVE_AND_ACUTE: u32 = HGK_BREVE | HGK_ACUTE;
const BREVE_AND_GRAVE: u32 = HGK_BREVE | HGK_GRAVE;

fn get_pua_index(letter: char, diacritics: u32) -> i32 {
    //turn off iota subscript and underdot temporarily
    //since these are added as combining diacritics later
    let i = match (diacritics & !HGK_IOTA_SUBSCRIPT) & !HGK_UNDERDOT {
        MACRON_AND_SMOOTH => 0,
        MACRON_AND_SMOOTH_AND_ACUTE => 1,
        MACRON_AND_SMOOTH_AND_GRAVE => 2,
        MACRON_AND_ROUGH => 3,
        MACRON_AND_ROUGH_AND_ACUTE => 4,
        MACRON_AND_ROUGH_AND_GRAVE => 5,
        MACRON_AND_ACUTE => 6,
        MACRON_AND_GRAVE => 7,
        BREVE_AND_SMOOTH => 8,
        BREVE_AND_SMOOTH_AND_ACUTE => 9,
        BREVE_AND_SMOOTH_AND_GRAVE => 10,
        BREVE_AND_ROUGH => 11,
        BREVE_AND_ROUGH_AND_ACUTE => 12,
        BREVE_AND_ROUGH_AND_GRAVE => 13,
        BREVE_AND_ACUTE => 14,
        BREVE_AND_GRAVE => 15,
        _ => return -1, //yes, return here
    };

    match letter {
        'α' => i,
        'ι' => i + 16,
        'υ' => i + 32,
        _ => -1,
    }
}

#[cfg(not(feature = "unicode-normalization"))]
fn get_precomposed(letter: char, diacritics_a: u32) -> char {
    let letter = match letter {
        'α' => 0,
        'ε' => 1,
        'η' => 2,
        'ι' => 3,
        'ο' => 4,
        'υ' => 5,
        'ω' => 6,
        'Α' => 7,
        'Ε' => 8,
        'Η' => 9,
        'Ι' => 10,
        'Ο' => 11,
        'Υ' => 12,
        'Ω' => 13,
        _ => return letter,
    };
    let p = diacritics_a & !HGK_UNDERDOT;
    let diacritics = if p == HGK_SMOOTH | HGK_ACUTE | HGK_IOTA_SUBSCRIPT {
        18
    } else if p == HGK_ROUGH | HGK_ACUTE | HGK_IOTA_SUBSCRIPT {
        19
    } else if p == HGK_SMOOTH | HGK_GRAVE | HGK_IOTA_SUBSCRIPT {
        21
    } else if p == HGK_ROUGH | HGK_GRAVE | HGK_IOTA_SUBSCRIPT {
        22
    } else if p == HGK_SMOOTH | HGK_CIRCUMFLEX | HGK_IOTA_SUBSCRIPT {
        24
    } else if p == HGK_ROUGH | HGK_CIRCUMFLEX | HGK_IOTA_SUBSCRIPT {
        25
    } else if p == HGK_SMOOTH | HGK_CIRCUMFLEX {
        12
    } else if p == HGK_ROUGH | HGK_CIRCUMFLEX {
        13
    } else if p == HGK_ACUTE | HGK_IOTA_SUBSCRIPT {
        17
    } else if p == HGK_GRAVE | HGK_IOTA_SUBSCRIPT {
        20
    } else if p == HGK_CIRCUMFLEX | HGK_IOTA_SUBSCRIPT {
        23
    } else if p == HGK_SMOOTH | HGK_IOTA_SUBSCRIPT {
        15
    } else if p == HGK_ROUGH | HGK_IOTA_SUBSCRIPT {
        16
    } else if p == HGK_ACUTE | HGK_DIAERESIS {
        2
    } else if p == HGK_SMOOTH | HGK_ACUTE {
        6
    } else if p == HGK_ROUGH | HGK_ACUTE {
        7
    } else if p == HGK_SMOOTH | HGK_GRAVE {
        9
    } else if p == HGK_ROUGH | HGK_GRAVE {
        10
    } else if p == HGK_DIAERESIS | HGK_GRAVE {
        28
    } else if p == HGK_DIAERESIS | HGK_CIRCUMFLEX {
        29
    } else if p == HGK_ACUTE {
        1
    } else if p == HGK_SMOOTH {
        3
    } else if p == HGK_ROUGH {
        4
    }
    /* HGK_ACUTE => 5, use tonos rather than oxia */
    else if p == HGK_GRAVE {
        8
    } else if p == HGK_CIRCUMFLEX {
        11
    } else if p == HGK_IOTA_SUBSCRIPT {
        14
    } else if p == HGK_DIAERESIS {
        26
    }
    /* HGK_DIAERESIS | HGK_ACUTE => 27, */
    else if p == HGK_MACRON {
        30
    } else if p == HGK_BREVE {
        31
    } else if p == HGK_NO_DIACRITICS {
        0
    } else {
        return '\u{0000}';
    };

    //println!("diacritics: {:?} {:?}", letter, diacritics);
    GREEK_PRECOMPOSED[letter][diacritics]
}

fn get_composing_chars(letter: char, diacritics: u32) -> Vec<char> {
    let mut s = vec![letter];
    if (diacritics & HGK_MACRON) == HGK_MACRON {
        s.push('\u{0304}');
    }
    if (diacritics & HGK_BREVE) == HGK_BREVE {
        s.push('\u{0306}');
    }
    if (diacritics & HGK_DIAERESIS) == HGK_DIAERESIS {
        s.push('\u{0308}');
    }
    if (diacritics & HGK_ROUGH) == HGK_ROUGH {
        s.push('\u{0314}');
    }
    if (diacritics & HGK_SMOOTH) == HGK_SMOOTH {
        s.push('\u{0313}');
    }
    if (diacritics & HGK_ACUTE) == HGK_ACUTE {
        s.push('\u{0301}');
    }
    if (diacritics & HGK_GRAVE) == HGK_GRAVE {
        s.push('\u{0300}');
    }
    if (diacritics & HGK_CIRCUMFLEX) == HGK_CIRCUMFLEX {
        s.push('\u{0342}');
    }
    if (diacritics & HGK_IOTA_SUBSCRIPT) == HGK_IOTA_SUBSCRIPT {
        s.push('\u{0345}');
    }
    if (diacritics & HGK_UNDERDOT) == HGK_UNDERDOT {
        s.push('\u{0323}');
    }
    s
}

//cargo test -- --nocapture
#[cfg(feature = "unicode-normalization")]
fn get_precomposed_string(letter: char, diacritics: u32) -> String {
    get_composing_chars(letter, diacritics)
        .into_iter()
        .nfc()
        .collect::<String>()
}

//cargo test --no-default-features -- --nocapture
/// Precomposed character for `letter` + `diacritics` (underdot ignored), or None
/// if Unicode has no single code point for that exact combination.
#[cfg(not(feature = "unicode-normalization"))]
fn precomposed_char(letter: char, diacritics: u32) -> Option<char> {
    let diacritics = diacritics & !HGK_UNDERDOT;
    if diacritics == HGK_NO_DIACRITICS {
        return Some(letter);
    }
    let c = match (letter, diacritics) {
        ('ρ', HGK_ROUGH) => 'ῥ',
        ('ρ', HGK_SMOOTH) => 'ῤ',
        ('Ρ', HGK_ROUGH) => 'Ῥ',
        // get_precomposed returns the letter unchanged for letters not in its table
        _ => get_precomposed(letter, diacritics),
    };
    if c == '\u{0000}' || c == letter {
        None
    } else {
        Some(c)
    }
}

/// Produces the same output as NFC without depending on unicode-normalization:
/// compose as many marks as possible (in canonical order) into one precomposed
/// character, then append the underdot (ccc 220, sorts before the marks above)
/// and any marks that could not be composed.
#[cfg(not(feature = "unicode-normalization"))]
fn get_precomposed_string(letter: char, diacritics: u32) -> String {
    if letter == '\u{0000}' {
        return String::new(); //no letter
    }

    // marks above the letter (ccc 230), in the same order as get_composing_chars()
    const MARKS_ABOVE: [(u32, char); 8] = [
        (HGK_MACRON, '\u{0304}'),
        (HGK_BREVE, '\u{0306}'),
        (HGK_DIAERESIS, '\u{0308}'),
        (HGK_ROUGH, '\u{0314}'),
        (HGK_SMOOTH, '\u{0313}'),
        (HGK_ACUTE, '\u{0301}'),
        (HGK_GRAVE, '\u{0300}'),
        (HGK_CIRCUMFLEX, '\u{0342}'),
    ];

    let mut base = letter;
    let mut composed = HGK_NO_DIACRITICS;
    let mut uncomposed: Vec<char> = vec![];

    for (diacritic, combining) in MARKS_ABOVE {
        if (diacritics & diacritic) != diacritic {
            continue;
        }
        // once one mark above fails to compose, NFC blocks the later ones
        if uncomposed.is_empty() {
            if let Some(c) = precomposed_char(letter, composed | diacritic) {
                base = c;
                composed |= diacritic;
                continue;
            }
        }
        uncomposed.push(combining);
    }

    // iota subscript (ccc 240) is not blocked by uncomposed marks above (ccc 230)
    if (diacritics & HGK_IOTA_SUBSCRIPT) == HGK_IOTA_SUBSCRIPT {
        match precomposed_char(letter, composed | HGK_IOTA_SUBSCRIPT) {
            Some(c) => base = c,
            None => uncomposed.push('\u{0345}'),
        }
    }

    let mut s = String::new();
    s.push(base);
    if (diacritics & HGK_UNDERDOT) == HGK_UNDERDOT {
        s.push('\u{0323}');
    }
    s.extend(uncomposed);
    s
}

fn get_pua_string(letter: char, diacritics: u32) -> String {
    let mut s = vec![];
    let idx = get_pua_index(letter, diacritics);
    if (0..=GREEK_LOWER_PUA.len() as i32 - 1).contains(&idx) {
        s.push(GREEK_LOWER_PUA[idx as usize]);

        if (diacritics & HGK_IOTA_SUBSCRIPT) == HGK_IOTA_SUBSCRIPT {
            s.push('\u{0345}');
        }
        if (diacritics & HGK_UNDERDOT) == HGK_UNDERDOT {
            s.push('\u{0323}');
        }
        s.into_iter().collect::<String>()
    } else {
        get_precomposed_string(letter, diacritics)
    }
}

pub enum HgkLetterType {
    HgkLongVowel,
    HgkShortVowel,
    HgkConsonant,
}

#[derive(Copy, Clone)]
pub enum HgkUnicodeMode {
    Precomposed,
    CombiningOnly,
    PrecomposedPUA,
}

#[derive(Eq, PartialEq, Debug)]
pub struct HGKLetter {
    pub letter: char,
    pub diacritics: u32,
}

pub trait GreekLetters {
    fn gkletters(&self) -> GreekLetterHolder<'_>;
}

impl GreekLetters for str {
    #[inline]
    fn gkletters(&self) -> GreekLetterHolder<'_> {
        new_gkletters(self)
    }
}

#[derive(Clone, Debug)]
pub struct GreekLetterHolder<'a> {
    string: &'a str,
    cursor: GreekLetterCursor,
    cursor_back: GreekLetterCursor,
}
/*
impl<'a> GreekLetterHolder<'a> {
    /*
    #[inline]
    ///pub fn as_str(&self) -> &'a str {
    ///    &self.string[self.cursor.cur_cursor()..self.cursor_back.cur_cursor()]
    ///}
    */
}
*/
impl<'a> Iterator for GreekLetterHolder<'a> {
    type Item = HGKLetter;

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let slen = self.cursor_back.cur_cursor() - self.cursor.cur_cursor();
        (cmp::min(slen, 1), Some(slen))
    }

    #[inline]
    fn next(&mut self) -> Option<HGKLetter> {
        let start = self.cursor.cur_cursor();
        if start == self.cursor_back.cur_cursor() {
            return None;
        }

        let r = self.cursor.next_boundary(self.string, 0);
        //println!("next: {} {} {}", start, self.cursor_back.cur_cursor(), r.as_ref().unwrap().as_ref().unwrap().letter);

        Some(r.unwrap().unwrap())
    }
}

impl<'a> DoubleEndedIterator for GreekLetterHolder<'a> {
    #[inline]
    fn next_back(&mut self) -> Option<HGKLetter> {
        let end = self.cursor_back.cur_cursor();
        if end == self.cursor.cur_cursor() {
            return None;
        }
        let prev = self.cursor_back.prev_boundary(self.string, 0);
        Some(prev.unwrap().unwrap())
    }
}

#[inline]
pub fn new_gkletters(s: &str) -> GreekLetterHolder<'_> {
    let len = s.len();
    GreekLetterHolder {
        string: s,
        cursor: GreekLetterCursor::new(0, len),
        cursor_back: GreekLetterCursor::new(len, len),
    }
}

#[derive(Clone, Debug)]
pub struct GreekLetterCursor {
    offset: usize,
    len: usize,
}

#[derive(PartialEq, Eq, Debug)]
pub enum GreekLetterError {
    InvalidOffset,
}

impl GreekLetterCursor {
    pub fn new(offset: usize, len: usize) -> GreekLetterCursor {
        GreekLetterCursor { offset, len }
    }

    // Not sure I'm gonna keep this, the advantage over new() seems thin.
    /// Set the cursor to a new location in the same string.
    pub fn set_cursor(&mut self, offset: usize) {
        if offset != self.offset {
            self.offset = offset;
        }
    }

    #[inline]
    /// The current offset of the cursor. Equal to the last value provided to
    /// `new()` or `set_cursor()`, or returned from `nxext_boundary()` or
    /// `prev_boundary()`.
    pub fn cur_cursor(&self) -> usize {
        self.offset
    }

    #[inline]
    pub fn next_boundary(
        &mut self,
        chunk: &str,
        chunk_start: usize,
    ) -> Result<Option<HGKLetter>, GreekLetterError> {
        if self.offset >= self.len {
            unreachable!("should never reach here");
            //return Ok(None);
        }

        let mut the_letter = '\u{0000}';
        let mut diacritics: u32 = 0;

        let mut iter = chunk[self.offset - chunk_start..].chars(); //nfd()
        let mut ch = iter.next().unwrap();
        //println!("next boundary: offset: {} {}", self.offset, ch);

        loop {
            if the_letter == '\u{0000}' && !hgk_is_combining(ch) {
                if ch as u32 >= 0x0370 && ch as u32 <= 0x03FF {
                    //basic greek conversion
                    the_letter = GREEK_BASIC[ch as usize - 0x0370].0;
                    diacritics |= GREEK_BASIC[ch as usize - 0x0370].1;

                    if the_letter == NOT_ACCENTABLE_CHAR || the_letter == '\u{0000}' {
                        the_letter = ch;
                    }
                } else if ch as u32 >= 0x1F00 && ch as u32 <= 0x1FFF {
                    //extended greek conversion
                    the_letter = GREEK_EXTENDED[ch as usize - 0x1F00].0;
                    diacritics |= GREEK_EXTENDED[ch as usize - 0x1F00].1;
                    if the_letter == NOT_ACCENTABLE_CHAR || the_letter == '\u{0000}' {
                        the_letter = ch;
                    }
                } else if ch as u32 >= 0xEAF0 && ch as u32 <= 0xEB8A {
                    //PUA conversion
                    the_letter = GREEK_PUA[ch as usize - 0xEAF0].0;
                    diacritics |= GREEK_PUA[ch as usize - 0xEAF0].1;
                    if the_letter == NOT_ACCENTABLE_CHAR || the_letter == '\u{0000}' {
                        the_letter = ch;
                    }
                } else {
                    the_letter = ch;
                }
            } else if hgk_is_combining(ch) {
                match ch {
                    '\u{0300}' => diacritics |= HGK_GRAVE,
                    '\u{0301}' => diacritics |= HGK_ACUTE,
                    '\u{0304}' => diacritics |= HGK_MACRON,
                    '\u{0306}' => diacritics |= HGK_BREVE,
                    '\u{0308}' => diacritics |= HGK_DIAERESIS,
                    '\u{0313}' => diacritics |= HGK_SMOOTH,
                    '\u{0314}' => diacritics |= HGK_ROUGH,
                    '\u{0323}' => diacritics |= HGK_UNDERDOT,
                    '\u{0342}' => diacritics |= HGK_CIRCUMFLEX,
                    '\u{0345}' => diacritics |= HGK_IOTA_SUBSCRIPT,
                    _ => {}
                }
            } else {
                //self.offset += ch.len_utf8();
                //else boundary character, return
                return Ok(Some(HGKLetter {
                    letter: the_letter,
                    diacritics,
                }));
            }

            self.offset += ch.len_utf8();
            if let Some(next_ch) = iter.next() {
                ch = next_ch;
            } else if self.offset == self.len {
                //at the end
                //println!("herehere2: {}", self.offset);
                //return Ok(None);
                return Ok(Some(HGKLetter {
                    letter: the_letter,
                    diacritics,
                }));
            } else {
                return Ok(None);
            }
        }
    }

    #[inline]
    pub fn prev_boundary(
        &mut self,
        chunk: &str,
        chunk_start: usize,
    ) -> Result<Option<HGKLetter>, GreekLetterError> {
        if self.offset == 0 {
            unreachable!("should never reach here");
            //return Ok(None);
        }

        let mut the_letter = '\u{0000}';
        let mut diacritics: u32 = 0;

        let mut iter = chunk[..self.offset - chunk_start].chars().rev(); //nfd()
        let mut ch = iter.next().unwrap();

        loop {
            if the_letter == '\u{0000}' && !hgk_is_combining(ch) {
                if ch as u32 >= 0x0370 && ch as u32 <= 0x03FF {
                    //basic greek conversion
                    the_letter = GREEK_BASIC[ch as usize - 0x0370].0;
                    diacritics |= GREEK_BASIC[ch as usize - 0x0370].1;

                    if the_letter == NOT_ACCENTABLE_CHAR || the_letter == '\u{0000}' {
                        the_letter = ch;
                    }
                } else if ch as u32 >= 0x1F00 && ch as u32 <= 0x1FFF {
                    //extended greek conversion
                    the_letter = GREEK_EXTENDED[ch as usize - 0x1F00].0;
                    diacritics |= GREEK_EXTENDED[ch as usize - 0x1F00].1;
                    if the_letter == NOT_ACCENTABLE_CHAR || the_letter == '\u{0000}' {
                        the_letter = ch;
                    }
                } else if ch as u32 >= 0xEAF0 && ch as u32 <= 0xEB8A {
                    //PUA conversion
                    the_letter = GREEK_PUA[ch as usize - 0xEAF0].0;
                    diacritics |= GREEK_PUA[ch as usize - 0xEAF0].1;
                    if the_letter == NOT_ACCENTABLE_CHAR || the_letter == '\u{0000}' {
                        the_letter = ch;
                    }
                } else {
                    the_letter = ch;
                }

                //found letter: move offset and return
                self.offset -= ch.len_utf8();
                return Ok(Some(HGKLetter {
                    letter: the_letter,
                    diacritics,
                }));
            } else if hgk_is_combining(ch) {
                match ch {
                    '\u{0300}' => diacritics |= HGK_GRAVE,
                    '\u{0301}' => diacritics |= HGK_ACUTE,
                    '\u{0304}' => diacritics |= HGK_MACRON,
                    '\u{0306}' => diacritics |= HGK_BREVE,
                    '\u{0308}' => diacritics |= HGK_DIAERESIS,
                    '\u{0313}' => diacritics |= HGK_SMOOTH,
                    '\u{0314}' => diacritics |= HGK_ROUGH,
                    '\u{0323}' => diacritics |= HGK_UNDERDOT,
                    '\u{0342}' => diacritics |= HGK_CIRCUMFLEX,
                    '\u{0345}' => diacritics |= HGK_IOTA_SUBSCRIPT,
                    _ => {}
                }
            }
            /*
            is this even reachable??
            else {
                //self.offset += ch.len_utf8();
                //else boundary character, return
                return Ok(Some(HGKLetter{letter:the_letter, diacritics}));
            }*/
            self.offset -= ch.len_utf8();

            if let Some(next_ch) = iter.next() {
                ch = next_ch;
            } else if self.offset == 0 {
                //at the end
                //println!("herehere2: {} {}", self.offset, diacritics);
                //return Ok(None);
                return Ok(Some(HGKLetter {
                    letter: the_letter,
                    diacritics,
                }));
            } else {
                return Ok(None);
            }
        }
    }
}
/************************************************/

impl HGKLetter {
    pub fn letter_type(&self) -> HgkLetterType {
        if self.letter.is_long() {
            HgkLetterType::HgkLongVowel
        } else if self.letter.is_long_or_short() {
            if (self.diacritics & HGK_MACRON) == HGK_MACRON {
                HgkLetterType::HgkLongVowel
            } else {
                HgkLetterType::HgkShortVowel
            }
        } else if self.letter.is_short() {
            HgkLetterType::HgkShortVowel
        } else {
            HgkLetterType::HgkConsonant
        }
    }

    fn from_str(l: &str) -> HGKLetter {
        let mut diacritics: u32 = 0;
        let mut the_letter: char = '\u{0000}';
        for (i, ch) in l.chars().enumerate() {
            if i == 0 {
                assert!(!hgk_is_combining(ch)); //"First char of letter is a combining mark."); just ignore it?

                if ch as u32 >= 0x0370 && ch as u32 <= 0x03FF {
                    //basic greek conversion
                    the_letter = GREEK_BASIC[ch as usize - 0x0370].0;
                    diacritics = GREEK_BASIC[ch as usize - 0x0370].1;

                    if the_letter == NOT_ACCENTABLE_CHAR {
                        the_letter = ch;
                    }
                } else if ch as u32 >= 0x1F00 && ch as u32 <= 0x1FFF {
                    //extended greek conversion
                    the_letter = GREEK_EXTENDED[ch as usize - 0x1F00].0;
                    diacritics = GREEK_EXTENDED[ch as usize - 0x1F00].1;
                } else if ch as u32 >= 0xEAF0 && ch as u32 <= 0xEB8A {
                    //PUA conversion
                    the_letter = GREEK_PUA[ch as usize - 0xEAF0].0;
                    diacritics = GREEK_PUA[ch as usize - 0xEAF0].1;
                } else {
                    the_letter = ch;
                }
                //not in the tables, e.g. lunate sigma or ano teleia: keep the character
                if the_letter == '\u{0000}' {
                    the_letter = ch;
                }
            } else {
                match ch {
                    '\u{0300}' => diacritics |= HGK_GRAVE,
                    '\u{0301}' => diacritics |= HGK_ACUTE,
                    '\u{0304}' => diacritics |= HGK_MACRON,
                    '\u{0306}' => diacritics |= HGK_BREVE,
                    '\u{0308}' => diacritics |= HGK_DIAERESIS,
                    '\u{0313}' => diacritics |= HGK_SMOOTH,
                    '\u{0314}' => diacritics |= HGK_ROUGH,
                    '\u{0323}' => diacritics |= HGK_UNDERDOT,
                    '\u{0342}' => diacritics |= HGK_CIRCUMFLEX,
                    '\u{0345}' => diacritics |= HGK_IOTA_SUBSCRIPT,
                    _ => break,
                }
            }
        }

        HGKLetter {
            letter: the_letter,
            diacritics,
        }
    }

    /*
    order:
    COMBINING_MACRON,
    COMBINING_BREVE,
    COMBINING_DIAERESIS,
    COMBINING_ROUGH_BREATHING,
    COMBINING_SMOOTH_BREATHING,
    COMBINING_ACUTE,
    COMBINING_GRAVE,
    COMBINING_CIRCUMFLEX,
    COMBINING_IOTA_SUBSCRIPT,
    COMBINING_UNDERDOT
    */
    pub fn to_string(&self, unicode_mode: HgkUnicodeMode) -> String {
        match unicode_mode {
            HgkUnicodeMode::CombiningOnly => get_composing_chars(self.letter, self.diacritics)
                .into_iter()
                .collect::<String>(),
            HgkUnicodeMode::PrecomposedPUA => get_pua_string(self.letter, self.diacritics),
            HgkUnicodeMode::Precomposed => get_precomposed_string(self.letter, self.diacritics),
        }
    }

    pub fn toggle_diacritic(&mut self, d: u32, on_only: bool) {
        if !self.is_legal(d) {
            return;
        }

        if self.diacritics & d != d || on_only {
            self.diacritics |= d;
        } else {
            self.diacritics &= !d; //turn off: rust uses !, C uses ~
                                   //return;
        }

        //turn off clashing diacritics:
        match d {
            HGK_ROUGH => {
                self.diacritics &= !(HGK_SMOOTH | HGK_DIAERESIS);
                self.remove_circumflex_without_breathing();
            }
            HGK_SMOOTH => {
                self.diacritics &= !(HGK_ROUGH | HGK_DIAERESIS);
                self.remove_circumflex_without_breathing();
            }
            HGK_ACUTE => {
                self.diacritics &= !(HGK_GRAVE | HGK_CIRCUMFLEX);
            }
            HGK_GRAVE => {
                self.diacritics &= !(HGK_ACUTE | HGK_CIRCUMFLEX);
            }
            HGK_CIRCUMFLEX => {
                self.diacritics &= !(HGK_ACUTE | HGK_GRAVE | HGK_MACRON | HGK_BREVE);
            }
            HGK_MACRON => {
                self.diacritics &= !(HGK_BREVE | HGK_CIRCUMFLEX);
            }
            HGK_BREVE => {
                self.diacritics &= !(HGK_MACRON | HGK_CIRCUMFLEX | HGK_IOTA_SUBSCRIPT);
            }
            HGK_IOTA_SUBSCRIPT => {
                self.diacritics &= !(HGK_BREVE);
            }
            HGK_DIAERESIS => {
                self.diacritics &= !(HGK_ROUGH | HGK_SMOOTH);
                if matches!(self.letter, 'Ι' | 'Υ') {
                    self.diacritics &= !(HGK_ACUTE | HGK_GRAVE | HGK_CIRCUMFLEX | HGK_MACRON);
                }
            }
            HGK_UNDERDOT => {}
            _ => {
                debug_assert!(false, "Unknown Diacritic passed")
            }
        }
    }

    //capitals only take a circumflex together with a breathing
    fn remove_circumflex_without_breathing(&mut self) {
        if self.letter.is_greek_capital_vowel()
            && (self.diacritics & (HGK_ROUGH | HGK_SMOOTH)) == HGK_NO_DIACRITICS
        {
            self.diacritics &= !HGK_CIRCUMFLEX;
        }
    }

    fn is_legal(&mut self, d: u32) -> bool {
        match d {
            HGK_ROUGH => self.letter.is_greek_vowel() || self.letter == 'ρ' || self.letter == 'Ρ',
            HGK_SMOOTH => {
                self.letter.is_greek_vowel()
                    || self.letter == 'ρ'
                    //capital rho does not take a smooth breathing, but an existing one can be turned off
                    || (self.letter == 'Ρ' && (self.diacritics & HGK_SMOOTH) == HGK_SMOOTH)
            }
            HGK_ACUTE => self.letter.is_greek_vowel(),
            HGK_GRAVE => self.letter.is_greek_vowel(),
            HGK_CIRCUMFLEX => {
                (self.letter.is_long_or_short() || self.letter.is_long())
                    //capitals need a breathing, but an existing circumflex can always be turned off
                    && (!self.letter.is_greek_capital_vowel()
                        || (self.diacritics & (HGK_ROUGH | HGK_SMOOTH | HGK_CIRCUMFLEX))
                            != HGK_NO_DIACRITICS)
            }
            HGK_MACRON => self.letter.is_long_or_short(),
            HGK_BREVE => self.letter.is_long_or_short(),
            HGK_IOTA_SUBSCRIPT => {
                matches!(self.letter, 'α' | 'ω' | 'η' | 'Α' | 'Ω' | 'Η')
            }
            HGK_DIAERESIS => {
                matches!(self.letter, 'ι' | 'υ' | 'Ι' | 'Υ')
            }
            HGK_UNDERDOT => true,
            _ => false,
        }
    }
}
/*
//https://doc.rust-lang.org/stable/rust-by-example/conversion/string.html
impl Display for HGKLetter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::result::Result {
        write!(f, "{}", self.to_string2(HgkUnicodeMode::Precomposed));
    }
}
*/
pub trait HGKIsLong {
    fn is_long(&self) -> bool;
}

impl HGKIsLong for char {
    fn is_long(&self) -> bool {
        matches!(self, 'η' | 'ω' | 'Η' | 'Ω')
    }
}

pub trait HGKIsShort {
    fn is_short(&self) -> bool;
}

impl HGKIsShort for char {
    fn is_short(&self) -> bool {
        matches!(self, 'ε' | 'ο' | 'Ε' | 'Ο')
    }
}

pub trait HGKIsLongOrShort {
    fn is_long_or_short(&self) -> bool;
}

impl HGKIsLongOrShort for char {
    fn is_long_or_short(&self) -> bool {
        matches!(self, 'α' | 'ι' | 'υ' | 'Α' | 'Ι' | 'Υ')
    }
}

pub trait HGKIsGreekVowel {
    fn is_greek_vowel(&self) -> bool;
    fn is_greek_capital_vowel(&self) -> bool;
}

impl HGKIsGreekVowel for char {
    fn is_greek_capital_vowel(&self) -> bool {
        matches!(self, 'Α' | 'Ε' | 'Η' | 'Ι' | 'Ο' | 'Υ' | 'Ω')
    }

    fn is_greek_vowel(&self) -> bool {
        //let letter2 = self.to_lowercase();
        matches!(
            self,
            'α' | 'ε' | 'η' | 'ι' | 'ο' | 'υ' | 'ω' | 'Α' | 'Ε' | 'Η' | 'Ι' | 'Ο' | 'Υ' | 'Ω'
        )
    }
}

pub fn hgk_strip_diacritics(l: &str, turnoff_diacritics: u32) -> String {
    //let b = l.gkletters();
    //println!("num: {}", b.collect::<Vec<HGKLetter>>().len() );
    l.gkletters()
        .map(|a| {
            HGKLetter {
                letter: a.letter,
                diacritics: a.diacritics & !turnoff_diacritics,
            }
            .to_string(HgkUnicodeMode::Precomposed)
        })
        .collect::<String>()
}

pub fn hgk_strip_diacritics_and_replace_circumflex_with_macron(
    l: &str,
    turnoff_diacritics: u32,
) -> String {
    //let b = l.gkletters();
    //println!("num: {}", b.collect::<Vec<HGKLetter>>().len() );
    l.gkletters()
        .map(|a| {
            let d = if (a.diacritics & HGK_CIRCUMFLEX) == HGK_CIRCUMFLEX && (a.letter == 'ι') {
                a.diacritics | HGK_MACRON
            } else {
                a.diacritics
            };
            HGKLetter {
                letter: a.letter,
                diacritics: d & !turnoff_diacritics,
            }
            .to_string(HgkUnicodeMode::Precomposed)
        })
        .collect::<String>()
}

//returns true if one or more of the bits in check_diacritics is/are set
pub fn hgk_has_diacritics(l: &str, check_diacritics: u32) -> bool {
    //let b = l.gkletters();
    //println!("num: {}", b.collect::<Vec<HGKLetter>>().len() );

    //turn off all other bits, see if it equals 0 or not
    for a in l.gkletters() {
        //.map(|a| HGKLetter{letter:a.letter, diacritics:a.diacritics & !turnoff_diacritics}.to_string(HgkUnicodeMode::PrecomposedPUA)).collect::<String>()
        if (a.diacritics & check_diacritics) != 0 {
            return true;
        }
    }
    false
}

pub fn hgk_convert(l: &str, mode: HgkUnicodeMode) -> String {
    //let b = l.gkletters();
    //println!("num: {}", b.collect::<Vec<HGKLetter>>().len() );
    l.gkletters().map(|a| a.to_string(mode)).collect::<String>()
}

//toggle diacritic on the last char of the string, then return full string
pub fn hgk_toggle_diacritic_str_end(
    s: &str,
    d: u32,
    on_only: bool,
    mode: HgkUnicodeMode,
) -> String {
    let slen = s.chars().count(); //count chars, not bytes
    if slen == 0 {
        return s.to_string();
    }
    let mut len = 1;
    for a in s.chars().rev() {
        if !hgk_is_combining(a) {
            break;
        }
        len += 1;
    }
    if len > slen {
        return s.to_string(); //only combining marks: there is no letter to change
    }

    len = slen - len;
    let mut start: String = s.chars().take(len).collect();
    let end: String = s.chars().skip(len).collect();

    //println!("slen {}, len {}", slen, len);
    let new = hgk_toggle_diacritic_str(&end, d, on_only, mode);
    //println!("{} - {} : {}", start, end, new);
    start.push_str(&new);
    start
}

pub fn hgk_toggle_diacritic_str(l: &str, d: u32, on_only: bool, mode: HgkUnicodeMode) -> String {
    if l.is_empty() {
        return String::new();
    }
    let mut letter = HGKLetter::from_str(l);
    letter.toggle_diacritic(d, on_only);
    letter.to_string(mode)
}

pub fn hgk_compare_sqlite(s1: &str, s2: &str) -> Ordering {
    match hgk_compare(s1, s2, 0xFFFFFFFF) {
        1 => Ordering::Greater,
        -1 => Ordering::Less,
        _ => Ordering::Equal,
    }
}

// fn compare_strings_ignore_duplicates(str1: &str, str2: &str) -> bool {
//     // Split input strings into vectors of unique elements
//     let vec1: Vec<&str> = str1.split(',').map(|s| s.trim()).collect();
//     let vec2: Vec<&str> = str2.split(',').map(|s| s.trim()).collect();

//     // Convert vectors to sets to eliminate duplicates
//     let set1: std::collections::HashSet<_> = vec1.into_iter().collect();
//     let set2: std::collections::HashSet<_> = vec2.into_iter().collect();

//     // Check if sets are equal
//     set1 == set2
// }

// if multiple forms and two or more forms are the same
// only need to match once
// ἐνέγκω, ἐνέγκω == ἐνέγκω, ἐνέγκω
// ἐνέγκω == ἐνέγκω, ἐνέγκω
// ἐνέγκω, ἐνέγxxx != ἐνέγκω, ἐνέγκω
// abc, def, def == abc, def, def
// abc, def == abc, def, def
pub fn hgk_compare_multiple_forms(str1: &str, str2: &str, ignore_duplicates: bool) -> bool {
    //we have to normalize the strings here,
    //otherwise HashSet might not remove duplicates properly
    let str1_norm = hgk_convert(str1, HgkUnicodeMode::CombiningOnly);
    let str2_norm = hgk_convert(str2, HgkUnicodeMode::CombiningOnly);

    let mut s1: Vec<&str> = str1_norm.split(',').map(|s| s.trim()).collect();
    let mut s2: Vec<&str> = str2_norm.split(',').map(|s| s.trim()).collect();

    //strip duplicate forms from vectors
    if ignore_duplicates {
        s1 = s1
            .into_iter()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect::<Vec<&str>>();
        s2 = s2
            .into_iter()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect::<Vec<&str>>();
    }

    //every form in s1 must be found in s2, and each form in s2 can only be matched once
    s1.len() == s2.len()
        && s1.iter().all(
            |a| match s2.iter().position(|b| hgk_compare(a, b, 0) == 0) {
                Some(i) => {
                    s2.swap_remove(i);
                    true
                }
                None => false,
            },
        )
}

//set compare_type to 0xFFFF for diacritic insensitive
pub fn hgk_compare(a: &str, b: &str, compare_type: u32) -> i32 {
    let mut a1 = a.gkletters();
    let mut b1 = b.gkletters();

    let mut a_letter: Option<HGKLetter>;
    let mut b_letter: Option<HGKLetter>;

    loop {
        a_letter = a1.next();
        b_letter = b1.next();
        if a_letter.is_none() || b_letter.is_none() {
            break;
        }

        /*
        //skip non-greek chars if option is set
        if ((compareType & _HK_IGNORE_UNKNOWN_CHARS) == _HK_IGNORE_UNKNOWN_CHARS && type1 == NOCHAR) {
            continue;
        }
        else if ((compareType & _HK_IGNORE_UNKNOWN_CHARS) == _HK_IGNORE_UNKNOWN_CHARS && type2 == NOCHAR) {
            continue;
        }
        */

        let lettera = a_letter.as_ref().unwrap().letter as usize;
        let letterb = b_letter.as_ref().unwrap().letter as usize;

        //if one or both characters are out of the greek range
        if !(0x0370..=0x03FF).contains(&lettera) && !(0x0370..=0x03FF).contains(&letterb) {
            match lettera.cmp(&letterb) {
                Ordering::Less => return -1,
                Ordering::Greater => return 1,
                Ordering::Equal => return 0,
            }
        } else if !(0x0370..=0x03FF).contains(&lettera) {
            //non-greek sorts before greek
            return -1;
        } else if !(0x0370..=0x03FF).contains(&letterb) {
            //non-greek sorts before greek
            return 1;
        }

        let a_sort: u32 = GREEK_BASIC[lettera - 0x0370].2;
        let b_sort: u32 = GREEK_BASIC[letterb - 0x0370].2;

        //if one letter sorts less than the other
        match a_sort.cmp(&b_sort) {
            Ordering::Less => return -1,
            Ordering::Greater => return 1,
            Ordering::Equal => (),
        }

        if (a_letter.as_ref().unwrap().diacritics & !compare_type)
            != (b_letter.as_ref().unwrap().diacritics & !compare_type)
        {
            if (a_letter.unwrap().diacritics & !compare_type)
                < (b_letter.unwrap().diacritics & !compare_type)
            {
                return -1;
            } else {
                return 1;
            }
        }
    }
    //here we have reached the end of one or both strings and they are still completely equal

    if a_letter.is_none() && b_letter.is_none() {
        //both at end
        0
    } else if a_letter.is_none() {
        //1 at end
        -1
    } else {
        //2 at end
        1
    }
}

#[inline]
pub fn hgk_is_combining(c: char) -> bool {
    matches!(
        c,
        '\u{0300}'
            | '\u{0301}'
            | '\u{0304}'
            | '\u{0306}'
            | '\u{0308}'
            | '\u{0313}'
            | '\u{0314}'
            | '\u{0323}'
            | '\u{0342}'
            | '\u{0345}'
    )
}

pub fn hgk_transliterate(input: usize) -> char {
    if (0x0061..=0x007A).contains(&input) {
        GREEK_LOWER[input - 0x0061]
    } else if (0x0041..=0x005A).contains(&input) {
        GREEK_UPPER[input - 0x0041]
    } else {
        '\u{0000}'
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    use core::primitive::char;
    use std::println;
    use unicode_normalization::char::compose;
    use unicode_normalization::UnicodeNormalization;

    #[test]
    fn csv_test() {
        //println!("{:?}", env::current_dir().unwrap());
        let csvfile = "gktest.csv";
        // if !Path::new(csvfile).is_file() {
        //     Err("CSV tests file does not exist")? //or: return Err("Bad request".into());
        // }

        let mut rdr = csv::Reader::from_path(csvfile).unwrap(); //Reader::from_reader(io::stdin());
                                                                //start on line 2 because header row
        for (line_number, result) in (2..).zip(rdr.records()) {
            // The iterator yields Result<StringRecord, Error>, so we check the error here.
            let record = result.unwrap();

            let diacritic = match record[1].trim() {
                //"none" => HGK_NO_DIACRITICS,
                "rough" => HGK_ROUGH,
                "smooth" => HGK_SMOOTH,
                "acute" => HGK_ACUTE,
                "grave" => HGK_GRAVE,
                "circumflex" => HGK_CIRCUMFLEX,
                "macron" => HGK_MACRON,
                "breve" => HGK_BREVE,
                "iotasub" => HGK_IOTA_SUBSCRIPT,
                "diaeresis" => HGK_DIAERESIS,
                "underdot" => HGK_UNDERDOT,
                _ => panic!("Invalid diacritic on line: {}.", line_number),
            };

            let only_on = match record[2].trim() {
                "onlyon" => true,
                "toggleoff" => false,
                _ => panic!("Invalid toggle off on line: {}.", line_number),
            };

            let mode = match record[3].trim() {
                "CombiningOnly" => HgkUnicodeMode::CombiningOnly,
                "PrecomposedPUA" => HgkUnicodeMode::PrecomposedPUA,
                "Precomposed" => HgkUnicodeMode::Precomposed,
                _ => panic!("Invalid unicode mode on line: {}.", line_number),
            };

            let is_equal = match record[5].trim() {
                "equal" => true,
                "notequal" => false,
                _ => panic!("Invalid equal on line: {}.", line_number),
            };

            if is_equal {
                assert_eq!(
                    hgk_toggle_diacritic_str(&hex_to_string(&record[0]), diacritic, only_on, mode),
                    hex_to_string(&record[4]),
                    "Error on line: {}.",
                    line_number
                );
            } else {
                assert_ne!(
                    hgk_toggle_diacritic_str(&hex_to_string(&record[0]), diacritic, only_on, mode),
                    hex_to_string(&record[4]),
                    "Error on line: {}.",
                    line_number
                );
            }
        }
    }

    #[allow(unused)]
    fn diacritic_name(a: u32) -> String {
        let diacritic = match a {
            //HGK_NO_DIACRITICS => "",
            HGK_ROUGH => "rough",
            HGK_SMOOTH => "smooth",
            HGK_ACUTE => "acute",
            HGK_GRAVE => "grave",
            HGK_CIRCUMFLEX => "circumflex",
            HGK_MACRON => "macron",
            HGK_BREVE => "breve",
            HGK_IOTA_SUBSCRIPT => "iotasub",
            HGK_DIAERESIS => "diaeresis",
            HGK_UNDERDOT => "underdot",
            _ => "",
        };
        diacritic.to_string()
    }

    //use itertools::Itertools;
    #[test]
    fn loop_test() {
        let vowels = vec!['α']; //,'ε','η','ι','ο','υ','ω','Α','Ε','Η','Ι','Ο','Υ','Ω','Ρ','ρ'];

        //all posible combinations:
        let diacritics = vec![
            vec![HGK_NO_DIACRITICS],
            vec![HGK_ROUGH],
            vec![HGK_SMOOTH],
            vec![HGK_ACUTE],
            vec![HGK_GRAVE],
            vec![HGK_CIRCUMFLEX],
            vec![HGK_MACRON],
            vec![HGK_BREVE],
            vec![HGK_IOTA_SUBSCRIPT],
            vec![HGK_DIAERESIS],
            vec![HGK_UNDERDOT],
            vec![HGK_ROUGH, HGK_ACUTE],
            vec![HGK_ROUGH, HGK_GRAVE],
            vec![HGK_ROUGH, HGK_CIRCUMFLEX],
            vec![HGK_SMOOTH, HGK_ACUTE],
            vec![HGK_SMOOTH, HGK_GRAVE],
            vec![HGK_SMOOTH, HGK_CIRCUMFLEX],
            vec![HGK_IOTA_SUBSCRIPT, HGK_ACUTE],
            vec![HGK_IOTA_SUBSCRIPT, HGK_GRAVE],
            vec![HGK_IOTA_SUBSCRIPT, HGK_CIRCUMFLEX],
            vec![HGK_SMOOTH, HGK_IOTA_SUBSCRIPT],
            vec![HGK_ROUGH, HGK_IOTA_SUBSCRIPT],
            vec![HGK_SMOOTH, HGK_MACRON],
            vec![HGK_ROUGH, HGK_MACRON],
            vec![HGK_SMOOTH, HGK_BREVE],
            vec![HGK_ROUGH, HGK_BREVE],
            vec![HGK_ACUTE, HGK_MACRON],
            vec![HGK_GRAVE, HGK_MACRON],
            vec![HGK_ACUTE, HGK_BREVE],
            vec![HGK_GRAVE, HGK_BREVE],
            vec![HGK_IOTA_SUBSCRIPT, HGK_BREVE],
            vec![HGK_IOTA_SUBSCRIPT, HGK_MACRON],
            vec![HGK_ACUTE, HGK_DIAERESIS],
            vec![HGK_GRAVE, HGK_DIAERESIS],
            //3
            vec![HGK_ROUGH, HGK_ACUTE, HGK_IOTA_SUBSCRIPT],
            vec![HGK_ROUGH, HGK_GRAVE, HGK_IOTA_SUBSCRIPT],
            vec![HGK_ROUGH, HGK_CIRCUMFLEX, HGK_IOTA_SUBSCRIPT],
            vec![HGK_SMOOTH, HGK_ACUTE, HGK_IOTA_SUBSCRIPT],
            vec![HGK_SMOOTH, HGK_GRAVE, HGK_IOTA_SUBSCRIPT],
            vec![HGK_SMOOTH, HGK_CIRCUMFLEX, HGK_IOTA_SUBSCRIPT],
            vec![HGK_ROUGH, HGK_ACUTE, HGK_MACRON],
            vec![HGK_ROUGH, HGK_GRAVE, HGK_MACRON],
            vec![HGK_SMOOTH, HGK_ACUTE, HGK_MACRON],
            vec![HGK_SMOOTH, HGK_GRAVE, HGK_MACRON],
            vec![HGK_ROUGH, HGK_IOTA_SUBSCRIPT, HGK_MACRON],
            vec![HGK_SMOOTH, HGK_IOTA_SUBSCRIPT, HGK_MACRON],
            vec![HGK_IOTA_SUBSCRIPT, HGK_ACUTE, HGK_MACRON],
            vec![HGK_IOTA_SUBSCRIPT, HGK_GRAVE, HGK_MACRON],
            //4
            vec![HGK_ROUGH, HGK_ACUTE, HGK_MACRON, HGK_IOTA_SUBSCRIPT],
            vec![HGK_ROUGH, HGK_GRAVE, HGK_MACRON, HGK_IOTA_SUBSCRIPT],
            vec![HGK_SMOOTH, HGK_ACUTE, HGK_MACRON, HGK_IOTA_SUBSCRIPT],
            vec![HGK_SMOOTH, HGK_GRAVE, HGK_MACRON, HGK_IOTA_SUBSCRIPT],
        ];

        // let diacritics = vec![HGK_NO_DIACRITICS, HGK_ROUGH, HGK_SMOOTH, HGK_ACUTE, HGK_GRAVE,
        // HGK_CIRCUMFLEX, HGK_MACRON, HGK_BREVE, HGK_IOTA_SUBSCRIPT, HGK_DIAERESIS, HGK_UNDERDOT];

        for c in vowels {
            for d_combo in &diacritics {
                let mut st = c.to_string();
                for d in d_combo.iter() {
                    st = hgk_toggle_diacritic_str_end(&st, *d, false, HgkUnicodeMode::Precomposed);
                }
                println!("{:?} {} {}", d_combo, st, string_to_hex(&st));
            }
        }
    }

    fn string_to_hex(str: &str) -> String {
        // hex::encode( str.encode_utf16().collect::<String>() )
        let mut a = String::from("");
        for c in str.chars() {
            a.push_str(&format!("{:04X} ", c as u32));
        }
        a.trim().to_string()
    }

    //make string from utf16 hex codepoints
    fn hex_to_string(s: &str) -> String {
        //https://stackoverflow.com/questions/3408706/hexadecimal-string-to-byte-array-in-c
        let b = hex::decode(s.replace(' ', "")).unwrap();

        let res: Vec<u16> = b
            .as_chunks::<2>()
            .0
            .iter()
            .map(|a| u16::from_be_bytes(*a))
            .collect();

        String::from_utf16(res.as_slice()).unwrap()
    }

    #[test]
    fn test_compare() {
        assert!(hgk_compare_multiple_forms("ἐνέγκω", "ἐνέγκω", false));
        assert!(!hgk_compare_multiple_forms(
            "ἐνέγκω",
            "ἐνέγκω, ἐνέγκω",
            false
        ));
        assert!(hgk_compare_multiple_forms(
            "ἐνέγκω",
            "ἐνέγκω, ἐνε\u{0301}γκω",
            true
        )); //string will be normalized, so counts as a duplicate
        assert!(hgk_compare_multiple_forms(
            "ἐνέγκω, ἐνέγκω",
            "ἐνέγκω, ἐνέγκω",
            true
        ));
        assert!(hgk_compare_multiple_forms(
            "ἐνέγκω, ἐνέγκω",
            "ἐνέγκω, ἐνέγκω",
            false
        ));
        assert!(hgk_compare_multiple_forms("ἐνέγκω", "ἐνέγκω, ἐνέγκω", true));
        assert!(!hgk_compare_multiple_forms("", "ἐνέγκω", true));

        assert!(hgk_compare_multiple_forms(
            " \r\n φέρει",
            "  φέρει  \r\n",
            true
        ));
        assert!(!hgk_compare_multiple_forms("φέρει", "φερε", true));
        assert!(hgk_compare_multiple_forms(
            "φέρει,φέρῃ",
            "φέρῃ,φέρει,  φέρει",
            true
        ));
        assert!(!hgk_compare_multiple_forms(
            "φέρει,φέρῃ",
            "φέρῃ,φέρει,  φέρει",
            false
        ));
        assert!(!hgk_compare_multiple_forms(
            "φέρει",
            "φέρῃ,  φέρει,φέρει",
            true
        ));

        assert!(hgk_compare_multiple_forms(
            "φέρει , φέρῃ ",
            "  φέρῃ   ,   φέρει",
            true
        ));
        assert!(hgk_compare_multiple_forms(
            " φέρει , φέρῃ ",
            "  φέρει   ,  φέρῃ ",
            true
        ));
        assert!(hgk_compare_multiple_forms("φέρει,φέρῃ", "φέρῃ,φέρει", true));
        assert!(!hgk_compare_multiple_forms("φέρει,φέρῃ", "φέρῃ,", true));
        assert!(!hgk_compare_multiple_forms("φέρει,", "φέρῃ,φέρει", true));
        assert!(!hgk_compare_multiple_forms("φέρει", "φέρῃ,φέρει", true));
        assert!(!hgk_compare_multiple_forms("φέρει,φέρῃ", "φέρῃ,", true));
        assert!(!hgk_compare_multiple_forms("φέρει,φέρῃ", "φέρῃ", true));
        assert!(!hgk_compare_multiple_forms("φέρει,φέρῃ", "φέρει", true));

        assert_eq!(hgk_compare("α", "α", 0), 0);
        assert_eq!(hgk_compare("α", "Α", 0), 0);
        assert_eq!(hgk_compare("Α", "Α", 0), 0);
        assert_eq!(hgk_compare("α", "β", 0), -1);
        assert_eq!(hgk_compare("β", "α", 0), 1);
        assert_eq!(hgk_compare("β", "ἄ", 0), 1);

        assert_eq!(hgk_compare("ω", "ω", 0), 0);
        assert_eq!(hgk_compare("α", "ω", 0), -1);
        assert_eq!(hgk_compare("ω", "α", 0), 1);

        assert_eq!(hgk_compare("αβ", "α", 0), 1);
        assert_eq!(hgk_compare("α", "αβ", 0), -1);
        assert_eq!(hgk_compare("αβ", "β", 0), -1);
        assert_eq!(hgk_compare("β", "αβ", 0), 1);

        assert_eq!(hgk_compare("ἄ", "α", 0xFFFFFFFF), 0);

        assert_eq!(hgk_compare_sqlite("α", "β"), Ordering::Less);
        assert_eq!(hgk_compare_sqlite("β", "α"), Ordering::Greater);
        assert_eq!(hgk_compare_sqlite("ἄ", "α"), Ordering::Equal);
        assert_eq!(hgk_compare_sqlite("α", "ἄ"), Ordering::Equal);

        //custom sort
        let mut v = vec!["βββ", "ααα", "ααβ,ωωω", "\u{EB07}αβα", "αα ωωω"];
        v.sort_by(|a, b| hgk_compare_sqlite(a, b));
        assert_eq!(v, vec!["αα ωωω", "ααα", "ααβ,ωωω", "\u{EB07}αβα", "βββ"]);
    }

    #[test]
    fn native_unicode() {
        //nfd-> nfc -> nfd round trip
        assert_eq!(
            "\u{1F04}".nfd().collect::<String>(),
            "\u{03B1}\u{0313}\u{0301}"
        );
        assert_eq!(
            "\u{03B1}\u{0313}\u{0301}".nfc().collect::<String>(),
            "\u{1F04}"
        );

        assert_eq!("\u{EAF0}".nfd().next(), Some('\u{EAF0}'));
        assert_eq!("\u{EAF0}".nfd().count(), 1);

        let s = "ἄβί".to_string();
        let a = s.nfd();
        assert_eq!(a.count(), 6);

        //let z4 = "\u{EAF0}".nfd();
        //println!("test pua: {}", z4);

        //let str = "ἄλφά";
        //let str2 = str.nfd().chars().iter().filter(|x| !unicode_normalization::char::is_combining_mark(x))

        assert_eq!(compose('A', '\u{30a}'), Some('Å'));

        let s = "ÅΩ";
        let c = s.nfc().collect::<String>();
        assert_eq!(c, "ÅΩ");

        assert_eq!(compose('\u{03B1}', '\u{0301}'), Some('\u{03AC}'));
        assert_eq!(compose('\u{03B1}', '\u{0301}'), Some('\u{03AC}'));
        assert_eq!('a', 'a');

        let a = "\u{03B1}\u{0301}";
        let b = "\u{03AC}";
        assert_ne!(a, b);

        let s = String::from("ἄ");
        let _v: Vec<char> = s.chars().collect();
    }

    #[test]
    fn vowel_lengths() {
        assert!('α'.is_long_or_short());
        assert!(!'α'.is_long());
        assert!(!'α'.is_short());
        assert!(!'ε'.is_long_or_short());
        assert!(!'ε'.is_long());
        assert!('ε'.is_short());
        assert!(!'η'.is_long_or_short());
        assert!('η'.is_long());
        assert!(!'η'.is_short());
        assert!('ι'.is_long_or_short());
        assert!(!'ι'.is_long());
        assert!(!'ι'.is_short());
        assert!(!'ο'.is_long_or_short());
        assert!(!'ο'.is_long());
        assert!('ο'.is_short());
        assert!('υ'.is_long_or_short());
        assert!(!'υ'.is_long());
        assert!(!'υ'.is_short());
        assert!(!'ω'.is_long_or_short());
        assert!('ω'.is_long());
        assert!(!'ω'.is_short());

        assert!('Α'.is_long_or_short());
        assert!(!'Α'.is_long());
        assert!(!'Α'.is_short());
        assert!(!'Ε'.is_long_or_short());
        assert!(!'Ε'.is_long());
        assert!('Ε'.is_short());
        assert!(!'Η'.is_long_or_short());
        assert!('Η'.is_long());
        assert!(!'Η'.is_short());
        assert!('Ι'.is_long_or_short());
        assert!(!'Ι'.is_long());
        assert!(!'Ι'.is_short());
        assert!(!'Ο'.is_long_or_short());
        assert!(!'Ο'.is_long());
        assert!('Ο'.is_short());
        assert!('Υ'.is_long_or_short());
        assert!(!'Υ'.is_long());
        assert!(!'Υ'.is_short());
        assert!(!'Ω'.is_long_or_short());
        assert!('Ω'.is_long());
        assert!(!'Ω'.is_short());
    }

    #[test]
    fn iterator_tests() {
        let s = "α\u{0304}\u{0313}\u{0301}βα\u{0313}\u{0301}"; //"\u{EB07}βἄ";
        let g = s.gkletters().collect::<Vec<HGKLetter>>();
        let b: &[_] = &[
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_MACRON | HGK_SMOOTH,
            },
            HGKLetter {
                letter: 'β',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_SMOOTH,
            },
        ];
        assert_eq!(g, b);

        let s = "α\u{0304}\u{0313}\u{0301}βἄ"; //"\u{EB07}βἄ";
        let g = s.gkletters().collect::<Vec<HGKLetter>>();
        let b: &[_] = &[
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_MACRON | HGK_SMOOTH,
            },
            HGKLetter {
                letter: 'β',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_SMOOTH,
            },
        ];
        assert_eq!(g, b);

        let s = "\u{EB07}βἄ"; //"ᾱ̓́βἄ";//
        let g = s.gkletters().collect::<Vec<HGKLetter>>();
        let b: &[_] = &[
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_MACRON | HGK_SMOOTH,
            },
            HGKLetter {
                letter: 'β',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_SMOOTH,
            },
        ];
        assert_eq!(g, b);

        let s = "\u{1F04}βἄ"; //"ᾱ̓́βἄ";//
        let g = s.gkletters().collect::<Vec<HGKLetter>>();
        let b: &[_] = &[
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_SMOOTH,
            },
            HGKLetter {
                letter: 'β',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_SMOOTH,
            },
        ];
        assert_eq!(g, b);

        let mut aaa = "άβγ".gkletters();
        assert_eq!(aaa.next().unwrap().letter, 'α');
        assert_eq!(aaa.next().unwrap().letter, 'β');
        assert_eq!(aaa.next().unwrap().letter, 'γ');
        assert_eq!(aaa.next(), None);

        let mut aaa = "άβγ".gkletters();
        assert_eq!(aaa.next_back().unwrap().letter, 'γ');
        assert_eq!(aaa.next_back().unwrap().letter, 'β');
        assert_eq!(aaa.next_back().unwrap().letter, 'α');
        assert_eq!(aaa.next_back(), None);

        let mut aaa = "\u{1FE1}".gkletters();
        assert_eq!(
            aaa.next().unwrap(),
            HGKLetter {
                letter: 'υ',
                diacritics: HGK_MACRON
            }
        );

        let mut aaa = "υ\u{0304}".gkletters();
        assert_eq!(
            aaa.next_back().unwrap(),
            HGKLetter {
                letter: 'υ',
                diacritics: HGK_MACRON
            }
        );

        let mut aaa = "λυ\u{0304}ε".gkletters();
        assert_eq!(
            aaa.next_back().unwrap(),
            HGKLetter {
                letter: 'ε',
                diacritics: 0
            }
        );
        assert_eq!(
            aaa.next_back().unwrap(),
            HGKLetter {
                letter: 'υ',
                diacritics: HGK_MACRON
            }
        );
        assert_eq!(
            aaa.next_back().unwrap(),
            HGKLetter {
                letter: 'λ',
                diacritics: 0
            }
        );
        assert_eq!(aaa.next_back(), None);

        let s = "αβγ";
        let g = s.gkletters().collect::<Vec<HGKLetter>>();
        let b: &[_] = &[
            HGKLetter {
                letter: 'α',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'β',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'γ',
                diacritics: 0,
            },
        ];
        assert_eq!(g, b);

        let s = "ᾱ̓́";
        let g = s.gkletters().collect::<Vec<HGKLetter>>();
        let b: &[_] = &[HGKLetter {
            letter: 'α',
            diacritics: HGK_ACUTE | HGK_MACRON | HGK_SMOOTH,
        }];
        assert_eq!(g, b);

        let s = "\u{EB07}";
        let g = s.gkletters().collect::<Vec<HGKLetter>>();
        let b: &[_] = &[HGKLetter {
            letter: 'α',
            diacritics: HGK_ACUTE | HGK_MACRON | HGK_SMOOTH,
        }];
        assert_eq!(g, b);

        let s = "\u{EB07}βἄ";
        let g = s.gkletters().collect::<Vec<HGKLetter>>();
        let b: &[_] = &[
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_MACRON | HGK_SMOOTH,
            },
            HGKLetter {
                letter: 'β',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'α',
                diacritics: HGK_ACUTE | HGK_SMOOTH,
            },
        ];
        assert_eq!(g, b);

        let s = "\u{EB07}βᾱ";
        let xxx = s
            .gkletters()
            .map(|a| HGKLetter {
                letter: a.letter,
                diacritics: 0,
            })
            .collect::<Vec<HGKLetter>>();
        let b: &[_] = &[
            HGKLetter {
                letter: 'α',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'β',
                diacritics: 0,
            },
            HGKLetter {
                letter: 'α',
                diacritics: 0,
            },
        ];
        assert_eq!(xxx, b);

        let s = "\u{EB07}βἄ";
        let xxx = s
            .gkletters()
            .map(|a| {
                HGKLetter {
                    letter: a.letter,
                    diacritics: 0,
                }
                .to_string(HgkUnicodeMode::PrecomposedPUA)
            })
            .collect::<String>();
        assert_eq!(xxx, "αβα");
    }

    #[test]
    fn convert_tests() {
        for l in 0x0370..0x03FF {
            let letter = char::from_u32(l).unwrap().to_string();

            let a = letter.nfd().collect::<String>();
            let b = a.nfc().collect::<String>();
            //println!("{:X}, {}, {}, {}", l, letter, a, b);

            //where the round trip should not be equal
            match l {
                0x0374 => (), // numeral sign
                0x037E => (), // question mark
                0x0387 => (), // raised dot
                _ => {
                    assert_eq!(letter, b);

                    let aa = hgk_convert(&letter, HgkUnicodeMode::CombiningOnly);
                    //where hgk_convert is different from nfd()
                    match l {
                        0x0385 => (), // GREEK DIALYTIKA TONOS
                        _ => {
                            assert_eq!(aa, a);
                        }
                    }
                }
            }
        }

        for l in 0x1F00..0x1FFF {
            let letter = char::from_u32(l).unwrap().to_string();

            let a = letter.nfd().collect::<String>();
            let b = a.nfc().collect::<String>();
            //println!("{:X}, {}, {}, {}", l, letter, a, b);

            //where the round trip should not be equal
            match l {
                0x1F71 => (), //alpha with acute -> tonos
                0x1F73 => (), //epsilon with acute -> tonos
                0x1F75 => (), //eta with acute -> tonos
                0x1F77 => (), //iota with acute -> tonos
                0x1F79 => (), //omicron with acute -> tonos
                0x1F7B => (), //upsilon with acute -> tonos
                0x1F7D => (), //omega with acute -> tonos
                0x1FBB => (), //cap alpha with acute -> tonos
                0x1FBE => (), //iota adscript -> small iota (03B9)
                0x1FC9 => (), //cap epsilon with acute -> tonos
                0x1FCB => (), //cap eta with acute -> tonos
                0x1FD3 => (), //iota diaeresis acute -> tonos
                0x1FDB => (), //cap iota with acute -> tonos
                0x1FE3 => (), //upsilon diaeresis acute -> tonos
                0x1FEB => (), //cap upsilon with acute -> tonos
                0x1FEE => (), //diaeresis tonos
                0x1FEF => (), //grave
                0x1FF9 => (), //cap omicron with acute -> tonos
                0x1FFB => (), //cap omega with acute -> tonos
                0x1FFD => (), //acute
                _ => {
                    //otherwise round trip will be equal
                    assert_eq!(letter, b);

                    let aa = hgk_convert(&letter, HgkUnicodeMode::CombiningOnly);
                    //where hgk_convert is different from nfd()
                    match l {
                        0x1FC1 => (), //circumflex diaeresis
                        0x1FCD => (), //smooth grave
                        0x1FCE => (), //smooth acute
                        0x1FCF => (), //smooth cirumflex
                        0x1FDD => (), //rough grave
                        0x1FDE => (), //rough acute
                        0x1FDF => (), //rough circumflex
                        0x1FED => (), //grave diaeresis
                        _ => {
                            assert_eq!(aa, a);
                        }
                    }
                }
            }
        }

        for l in 0xEAF0..0xEB8A {
            let letter = char::from_u32(l).unwrap().to_string();

            let a = hgk_convert(&letter, HgkUnicodeMode::CombiningOnly);
            let b = hgk_convert(&a, HgkUnicodeMode::PrecomposedPUA);
            assert_eq!(letter, b);
        }
    }

    #[test]
    fn mytest() {
        //println!("{:?}", env::current_dir().unwrap());

        assert_eq!(hex_to_string("03B1 0304 03B2"), "α\u{0304}β");

        assert_eq!(hgk_strip_diacritics("ἄβ", 0xFFFFFFFF), "αβ");
        assert_eq!(hgk_strip_diacritics("\u{EB07}", 0xFFFFFFFF), "α");
        assert_eq!(
            hgk_strip_diacritics("α\u{0304}\u{0313}\u{0301}", 0xFFFFFFFF),
            "α"
        );

        assert!(hgk_has_diacritics(
            "άῶ",
            HGK_ACUTE | HGK_CIRCUMFLEX | HGK_GRAVE
        ));
        assert!(hgk_has_diacritics(
            "αῶ",
            HGK_ACUTE | HGK_CIRCUMFLEX | HGK_GRAVE
        ));
        assert!(hgk_has_diacritics(
            "άω",
            HGK_ACUTE | HGK_CIRCUMFLEX | HGK_GRAVE
        ));
        assert!(!hgk_has_diacritics(
            "ἀω",
            HGK_ACUTE | HGK_CIRCUMFLEX | HGK_GRAVE
        ));
        assert!(hgk_has_diacritics(
            "ἄω",
            HGK_ACUTE | HGK_CIRCUMFLEX | HGK_GRAVE
        ));
        assert!(hgk_has_diacritics(
            "ἀώ",
            HGK_ACUTE | HGK_CIRCUMFLEX | HGK_GRAVE
        ));
        assert!(!hgk_has_diacritics(
            "αω",
            HGK_ACUTE | HGK_CIRCUMFLEX | HGK_GRAVE
        ));

        assert_eq!(
            hgk_convert("\u{EB07}", HgkUnicodeMode::CombiningOnly),
            "α\u{0304}\u{0313}\u{0301}"
        );
        assert_eq!(
            hgk_convert("α\u{0304}\u{0313}\u{0301}", HgkUnicodeMode::PrecomposedPUA),
            "\u{EB07}"
        );

        assert_eq!(GREEK_LOWER_PUA.len() as i32 - 1, 47);

        assert_eq!(MACRON_AND_SMOOTH, HGK_MACRON | HGK_SMOOTH);

        assert_eq!(hgk_transliterate(0x0000), '\u{0000}');
        assert_eq!(hgk_transliterate(0x0040), '\u{0000}');
        assert_eq!(hgk_transliterate(0x0061), '\u{03B1}');
        assert_eq!(hgk_transliterate(0x007B), '\u{0000}');

        let _aa = HGKLetter::from_str("\u{EAF0}");

        let a2 = HGKLetter::from_str("\u{03B1}\u{0301}");
        assert_eq!(a2.diacritics & HGK_ACUTE, HGK_ACUTE);
        assert_eq!(a2.letter, '\u{03B1}');
        let a3 = HGKLetter::from_str("\u{03AC}");
        assert_eq!(a3.diacritics & HGK_ACUTE, HGK_ACUTE);
        assert_eq!(a3.letter, '\u{03B1}');

        let mut s: HGKLetter = HGKLetter {
            letter: 'α',
            diacritics: HGK_ACUTE | HGK_GRAVE,
        };
        assert_eq!(s.diacritics & HGK_ACUTE, HGK_ACUTE);
        assert_ne!(s.diacritics & HGK_CIRCUMFLEX, HGK_CIRCUMFLEX);

        s.toggle_diacritic(HGK_CIRCUMFLEX, true);
        assert_eq!(s.diacritics & HGK_CIRCUMFLEX, HGK_CIRCUMFLEX);
        //don't toggle off, if on_only is set
        s.toggle_diacritic(HGK_CIRCUMFLEX, true);
        assert_eq!(s.diacritics & HGK_CIRCUMFLEX, HGK_CIRCUMFLEX);
        //turn off
        s.toggle_diacritic(HGK_CIRCUMFLEX, false);
        assert_ne!(s.diacritics & HGK_CIRCUMFLEX, HGK_CIRCUMFLEX);

        let mut a1 = HGKLetter::from_str("υ");
        assert_eq!(a1.letter, 'υ');
        assert_eq!(a1.diacritics, HGK_NO_DIACRITICS);
        a1.toggle_diacritic(HGK_MACRON, false);
        assert_eq!(a1.letter, 'υ');
        assert_eq!(a1.diacritics, HGK_MACRON);
        assert_eq!(get_pua_index(a1.letter, a1.diacritics), -1);
        assert_eq!(a1.to_string(HgkUnicodeMode::PrecomposedPUA), "\u{1FE1}");

        assert_eq!(
            hgk_toggle_diacritic_str("ι", HGK_MACRON, false, HgkUnicodeMode::PrecomposedPUA),
            "\u{1FD1}"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("ι", HGK_MACRON, false, HgkUnicodeMode::Precomposed),
            "\u{1FD1}"
        );

        assert_eq!(
            hgk_toggle_diacritic_str("υ", HGK_MACRON, false, HgkUnicodeMode::PrecomposedPUA),
            "\u{1FE1}"
        );

        assert_eq!(
            hgk_toggle_diacritic_str("α", HGK_UNDERDOT, false, HgkUnicodeMode::PrecomposedPUA),
            "\u{03B1}\u{0323}"
        );

        assert_eq!(
            hgk_toggle_diacritic_str("ἀ", HGK_MACRON, false, HgkUnicodeMode::PrecomposedPUA),
            "\u{EB04}"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("ἄ", HGK_MACRON, false, HgkUnicodeMode::PrecomposedPUA),
            "\u{EB07}"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("ὺ", HGK_BREVE, false, HgkUnicodeMode::PrecomposedPUA),
            "\u{EB83}"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("α", HGK_ACUTE, false, HgkUnicodeMode::PrecomposedPUA),
            "\u{03AC}"
        );

        assert_eq!(
            hgk_toggle_diacritic_str("α", HGK_ACUTE, false, HgkUnicodeMode::Precomposed),
            "\u{03AC}"
        ); //ά");
        assert_eq!(
            hgk_toggle_diacritic_str("ὰ", HGK_ACUTE, false, HgkUnicodeMode::Precomposed),
            "\u{03AC}"
        ); //ά");
        assert_eq!(
            hgk_toggle_diacritic_str("α", HGK_ACUTE, false, HgkUnicodeMode::CombiningOnly),
            "\u{03B1}\u{0301}"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("α", HGK_CIRCUMFLEX, false, HgkUnicodeMode::CombiningOnly),
            "\u{03B1}\u{0342}"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("α", HGK_CIRCUMFLEX, false, HgkUnicodeMode::Precomposed),
            "\u{1FB6}"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("ε", HGK_CIRCUMFLEX, false, HgkUnicodeMode::Precomposed),
            "ε"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("ω", HGK_CIRCUMFLEX, false, HgkUnicodeMode::Precomposed),
            "ῶ"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("ρ", HGK_ROUGH, false, HgkUnicodeMode::Precomposed),
            "ῥ"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("Ρ", HGK_ROUGH, false, HgkUnicodeMode::Precomposed),
            "Ῥ"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("ρ", HGK_SMOOTH, false, HgkUnicodeMode::Precomposed),
            "ῤ"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("Ρ", HGK_SMOOTH, false, HgkUnicodeMode::Precomposed),
            "Ρ"
        ); //capital rho does not take a smooth breathing
        assert_eq!(
            hgk_toggle_diacritic_str("Ῥ", HGK_SMOOTH, false, HgkUnicodeMode::Precomposed),
            "Ῥ"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("Ρ\u{0313}", HGK_SMOOTH, false, HgkUnicodeMode::Precomposed),
            "Ρ"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("Ρ\u{0313}", HGK_ROUGH, false, HgkUnicodeMode::Precomposed),
            "Ῥ"
        );
        assert_eq!(
            hgk_toggle_diacritic_str("Ρ\u{0313}", HGK_ROUGH, false, HgkUnicodeMode::CombiningOnly),
            "Ρ\u{0314}"
        );
    }

    // Precomposed output without unicode-normalization must match real NFC
    // for every letter and every combination of diacritics.
    #[cfg(not(feature = "unicode-normalization"))]
    #[test]
    fn precomposed_matches_nfc() {
        let letters = [
            'α', 'ε', 'η', 'ι', 'ο', 'υ', 'ω', 'ρ', 'Α', 'Ε', 'Η', 'Ι', 'Ο', 'Υ', 'Ω', 'Ρ', 'β',
            'σ',
        ];
        let all = [
            HGK_MACRON,
            HGK_BREVE,
            HGK_DIAERESIS,
            HGK_ROUGH,
            HGK_SMOOTH,
            HGK_ACUTE,
            HGK_GRAVE,
            HGK_CIRCUMFLEX,
            HGK_IOTA_SUBSCRIPT,
            HGK_UNDERDOT,
        ];
        let mut checked = 0;
        for letter in letters {
            for bits in 0u32..(1 << all.len()) {
                let diacritics = all
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| bits & (1 << i) != 0)
                    .fold(HGK_NO_DIACRITICS, |acc, (_, d)| acc | d);
                let nfd: String = get_composing_chars(letter, diacritics)
                    .into_iter()
                    .collect();
                let expected: String = nfd.nfc().collect();
                assert_eq!(
                    get_precomposed_string(letter, diacritics),
                    expected,
                    "get_precomposed_string {:?} {:#x}",
                    letter,
                    diacritics
                );
                // also through the public API, from both NFD and NFC input
                for input in [nfd.clone(), expected.clone()] {
                    assert_eq!(
                        hgk_convert(&input, HgkUnicodeMode::Precomposed),
                        expected,
                        "hgk_convert {:?} {:#x}",
                        letter,
                        diacritics
                    );
                }
                checked += 1;
            }
        }
        println!("checked {} combinations against NFC", checked);
    }

    #[test]
    fn compare_multiple_forms_matches_each_form_once() {
        //(forms, forms, result when keeping duplicates, result when ignoring duplicates)
        let cases = [
            ("ἐνέγκω, ἐνέγκω", "ἐνέγκω, λύω", false, false),
            ("abc, abc, def", "abc, def, def", false, true),
            ("abc, def, def", "def, abc, def", true, true),
            ("abc, def", "abc, def, def", false, true),
            ("λύω, ἐνέγκω", "ἐνε\u{0301}γκω,λύω", true, true),
            ("abc, def", "abc, xyz", false, false),
        ];
        for (a, b, keep, ignore) in cases {
            //the order of the arguments must not matter
            for (x, y) in [(a, b), (b, a)] {
                assert_eq!(hgk_compare_multiple_forms(x, y, false), keep, "{x} / {y}");
                assert_eq!(hgk_compare_multiple_forms(x, y, true), ignore, "{x} / {y}");
            }
        }
    }

    #[test]
    fn toggle_keeps_unknown_characters() {
        let modes = [
            HgkUnicodeMode::Precomposed,
            HgkUnicodeMode::PrecomposedPUA,
            HgkUnicodeMode::CombiningOnly,
        ];
        for mode in modes {
            //lunate sigma, stigma, theta symbol, ano teleia, Greek question mark
            for s in ["λϲ", "αϛ", "αϑ", "α\u{0387}", "α\u{037E}"] {
                //the unicode-normalization feature changes e.g. U+0387 to the equivalent U+00B7
                let res = hgk_toggle_diacritic_str_end(s, HGK_ACUTE, false, mode);
                assert_eq!(res.nfc().collect::<String>(), s.nfc().collect::<String>());
            }
            assert_eq!(hgk_toggle_diacritic_str("", HGK_ACUTE, false, mode), "");
            //only a combining mark
            let s = "\u{0301}";
            assert_eq!(hgk_toggle_diacritic_str_end(s, HGK_ACUTE, false, mode), s);

            //no key may delete a character or produce NUL
            for ch in ('\u{0020}'..='\u{FFFF}').filter(|c| !hgk_is_combining(*c)) {
                for d in [HGK_ROUGH, HGK_ACUTE, HGK_CIRCUMFLEX, HGK_IOTA_SUBSCRIPT] {
                    let res = hgk_toggle_diacritic_str_end(&ch.to_string(), d, false, mode);
                    assert!(!res.is_empty() && !res.contains('\u{0000}'), "{:?}", ch);
                }
            }
        }
    }

    #[test]
    fn capital_letter_rules() {
        let toggle =
            |s: &str, d| hgk_toggle_diacritic_str(s, d, false, HgkUnicodeMode::Precomposed);
        //iota subscript and diaeresis
        assert_eq!(toggle("Α", HGK_IOTA_SUBSCRIPT), "\u{1FBC}");
        assert_eq!(toggle("Ἠ", HGK_IOTA_SUBSCRIPT), "\u{1F98}");
        assert_eq!(toggle("ᾨ", HGK_IOTA_SUBSCRIPT), "\u{1F68}");
        assert_eq!(toggle("Ε", HGK_IOTA_SUBSCRIPT), "Ε");
        assert_eq!(toggle("Ι", HGK_DIAERESIS), "\u{03AA}");
        assert_eq!(toggle("Ύ", HGK_DIAERESIS), "\u{03AB}");
        assert_eq!(toggle("Ϋ", HGK_DIAERESIS), "Υ");
        assert_eq!(toggle("Α", HGK_DIAERESIS), "Α");
        //circumflex only with a breathing
        assert_eq!(toggle("Η", HGK_CIRCUMFLEX), "Η");
        assert_eq!(toggle("Ή", HGK_CIRCUMFLEX), "Ή");
        assert_eq!(toggle("Ἠ", HGK_CIRCUMFLEX), "\u{1F2E}");
        assert_eq!(toggle("ᾩ", HGK_CIRCUMFLEX), "\u{1FAF}");
        assert_eq!(toggle("Ἦ", HGK_CIRCUMFLEX), "\u{1F28}");
        assert_eq!(toggle("Ἦ", HGK_ROUGH), "\u{1F2F}"); //change breathing
        assert_eq!(toggle("Ἦ", HGK_SMOOTH), "Η"); //removing the breathing removes both
        assert_eq!(toggle("Η\u{0342}", HGK_CIRCUMFLEX), "Η"); //existing text
                                                              //lower case is not affected
        assert_eq!(toggle("η", HGK_CIRCUMFLEX), "ῆ");
        assert_eq!(toggle("ἦ", HGK_SMOOTH), "ῆ");
    }

    #[test]
    fn precomposed_table_fixes() {
        let p = HgkUnicodeMode::Precomposed;
        // U+1FAF used to come out as U+AFAF
        assert_eq!(hgk_convert("\u{1FAF}", p), "\u{1FAF}");
        assert_eq!(
            hgk_convert("\u{03A9}\u{0314}\u{0342}\u{0345}", p),
            "\u{1FAF}"
        );
        // iota with breve is U+1FD0; eta has no precomposed breve form
        assert_eq!(hgk_convert("\u{03B9}\u{0306}", p), "\u{1FD0}");
        assert_eq!(hgk_convert("\u{03B7}\u{0306}", p), "\u{03B7}\u{0306}");
        // capital + iota (prosgegrammeni) without breathing
        assert_eq!(hgk_convert("\u{0391}\u{0345}", p), "\u{1FBC}");
        assert_eq!(hgk_convert("\u{0397}\u{0345}", p), "\u{1FCC}");
        assert_eq!(hgk_convert("\u{03A9}\u{0345}", p), "\u{1FFC}");
    }
}
