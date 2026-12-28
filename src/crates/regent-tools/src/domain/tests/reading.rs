use super::*;

/// Lines of text as a reader would return them: 10 px a letter, 20 px high,
/// 30 px apart, starting at `x`.
fn page(lines: &[(i32, i32, &str)]) -> Vec<Word> {
    let mut words = Vec::new();
    for (line, (x, y, text)) in lines.iter().enumerate() {
        let mut x = *x;
        for word in text.split(' ') {
            let width = 10 * word.chars().count() as i32;
            let rect = Rect {
                x,
                y: *y,
                width,
                height: 20,
            };
            words.push(Word {
                text: word.into(),
                rect,
                line,
                front: false,
            });
            x += width + 10;
        }
    }
    words
}

fn at(p: &Passage) -> Vec<(i32, i32, i32, i32)> {
    p.lines
        .iter()
        .map(|r| (r.x, r.y, r.width, r.height))
        .collect()
}

#[test]
fn a_word_or_a_phrase_is_found_exactly_where_it_is_written() {
    let words = page(&[(0, 0, "Page Layout, Insert"), (0, 30, "Save as a copy")]);
    let one = find_phrase(&words, "layout");
    assert_eq!(one.len(), 1);
    assert_eq!((at(&one[0]), one[0].off), (vec![(50, 0, 70, 20)], 0));
    assert_eq!(at(&find_phrase(&words, "Save as")[0]), [(0, 30, 70, 20)]);
    assert!(find_phrase(&words, "Export").is_empty());
    assert!(
        find_phrase(&words, " ... ").is_empty(),
        "nothing to look for"
    );
}

#[test]
fn a_sentence_is_followed_onto_the_next_line_of_its_own_column() {
    // Two columns side by side: the reader gives each line on its own.
    let words = page(&[
        (0, 0, "Revenue grew twelve"),
        (400, 0, "Costs stayed flat"),
        (0, 30, "percent last quarter."),
        (400, 30, "in every region."),
    ]);
    let found = find_phrase(&words, "twelve percent last");
    assert_eq!(at(&found[0]), [(130, 0, 60, 20), (0, 30, 120, 20)]);
    let whole = found[0].whole();
    assert_eq!(
        (whole.x, whole.y, whole.width, whole.height),
        (0, 0, 190, 50)
    );
    // Never across to the other column.
    assert!(find_phrase(&words, "twelve in every").is_empty());
    assert_eq!(find_phrase(&words, "flat in every").len(), 1);
}

#[test]
fn a_misread_letter_still_matches_but_the_exact_word_wins() {
    let words = page(&[(0, 0, "0rientation Expert")]);
    assert_eq!(find_phrase(&words, "Orientation")[0].off, 1);
    assert_eq!(
        find_phrase(&words, "Export")[0].off,
        1,
        "the nearest there is"
    );
    let both = page(&[(0, 0, "Expert Export")]);
    let found = find_phrase(&both, "Export");
    assert_eq!((found.len(), found[0].off), (1, 0));
    // Short words are too easily something else.
    assert!(find_phrase(&page(&[(0, 0, "Safe")]), "Save").is_empty());
}

#[test]
fn every_place_it_is_written_is_returned() {
    let words = page(&[(0, 0, "Save the file"), (0, 300, "Save")]);
    assert_eq!(find_phrase(&words, "save").len(), 2);
}

#[test]
fn a_menu_item_stands_apart_and_a_word_in_a_sentence_does_not() {
    let words = page(&[(0, 0, "Save the file")]);
    assert!(!find_phrase(&words, "save")[0].apart);
    assert!(find_phrase(&words, "save the file")[0].apart);
    let mut menu = page(&[(0, 0, "File Edit View")]);
    menu[1].rect.x += 20;
    menu[2].rect.x += 40;
    assert!(find_phrase(&menu, "edit")[0].apart);
}

#[test]
fn only_text_that_is_beyond_doubt_needs_no_second_look() {
    let menu = page(&[
        (0, 0, "Layout"),
        (0, 60, "Export the report"),
        (0, 120, "Ok"),
    ]);
    let sure = |phrase, target| only_place(&menu, phrase, target).is_some();
    assert!(sure("Layout", "the Layout tab in the ribbon"));
    assert!(sure(
        "export the report",
        "the line that says export the report"
    ));
    assert!(
        !sure("Export", "the Export button"),
        "part of a sentence, so maybe not the button"
    );
    assert!(!sure("Ok", "the Ok button"), "two letters are everywhere");
    assert!(!sure("Layout", "the checkbox next to Layout"));
    assert!(!sure("Layout", "the Layout icon"));
    assert!(!sure("Layuot", "the Layuot tab"), "not word for word");
    let twice = page(&[(0, 0, "Layout"), (0, 60, "Layout")]);
    assert!(only_place(&twice, "Layout", "the Layout tab").is_none());
}

#[test]
fn the_window_in_front_comes_before_the_ones_behind() {
    let mut words = page(&[(0, 0, "Layout"), (0, 60, "Layout")]);
    words[1].front = true;
    let place = only_place(&words, "Layout", "the Layout tab").unwrap();
    assert_eq!(at(&place), [(0, 60, 60, 20)]);
}
