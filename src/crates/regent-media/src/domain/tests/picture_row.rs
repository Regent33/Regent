use super::*;

fn row(names: &[&str]) -> Result<PictureRow, String> {
    let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    picture_row(&names).map_err(|e| e.to_string())
}

#[test]
fn a_row_is_found_however_it_is_numbered() {
    let blender = row(&["0002.png", "0001.png", "0003.png", "notes.txt", "thumb.png"]).unwrap();
    assert_eq!(
        (blender.pattern.as_str(), blender.first, blender.count),
        ("%04d.png", 1, 3)
    );
    assert_eq!(blender.first_name, "0001.png");
    // Blender's own name for a part rendered later starts at its frame.
    let part = row(&["50% a_0240.PNG", "50% a_0241.PNG"]).unwrap();
    assert_eq!(
        (part.pattern.as_str(), part.first),
        ("50%% a_%04d.PNG", 240)
    );
    let bare = row(&["f9.png", "f10.png", "f11.png"]).unwrap();
    assert_eq!((bare.pattern.as_str(), bare.first), ("f%01d.png", 9));
}

#[test]
fn what_would_make_a_short_or_mixed_film_is_refused() {
    let gap = row(&["01.png", "02.png", "05.png", "07.png"]).unwrap_err();
    assert!(gap.contains("missing: 3 to 4, 6."), "{gap}");
    let every_other: Vec<String> = (1..20).map(|n| format!("{:02}.png", n * 2)).collect();
    let refs: Vec<&str> = every_other.iter().map(String::as_str).collect();
    assert!(row(&refs).unwrap_err().contains("and 13 more gaps"));
    assert!(
        row(&["a_01.png", "b_02.png"])
            .unwrap_err()
            .contains("'a_' and 'b_'")
    );
    assert!(
        row(&["1.png", "02.png"])
            .unwrap_err()
            .contains("as many digits")
    );
    assert!(
        row(&["cover.png", "a.jpg"])
            .unwrap_err()
            .contains("no numbered PNG")
    );
}
