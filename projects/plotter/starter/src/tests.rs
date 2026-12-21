use super::*;

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9, "{actual} vs {expected}");
}

#[test]
fn distance_handles_diagonals_and_order() {
    let a = Point { x: 5.0, y: 8.0 };
    let b = Point { x: 2.0, y: 4.0 };
    near(a.distance(b), 5.0);
    near(b.distance(a), 5.0);
    near(a.distance(a), 0.0);
}

#[test]
fn point_accepts_decimals_and_edges() {
    assert_eq!(parse_point("0,0.5").unwrap(), Point { x: 0.0, y: 0.5 });
    assert_eq!(parse_point("148,105").unwrap(), Point { x: WIDTH, y: HEIGHT });
}

#[test]
fn point_rejects_bad_fields() {
    for token in ["", "3", "3,", ",4", "3,4,5", "a,4", "3,four"] {
        assert!(parse_point(token).is_err(), "accepted {token:?}");
    }
}

#[test]
fn point_rejects_non_finite_or_off_page() {
    for token in ["NaN,7", "7,NaN", "inf,0", "1,-inf", "-1,0", "0,-1",
                  "148.001,50", "120,105.001"] {
        assert!(parse_point(token).is_err(), "accepted {token:?}");
    }
}

#[test]
fn parse_preserves_stroke_order() {
    let drawing = parse("  # test\r\n\r\n  2,3\t4,5  \r\n7,8 9,10").unwrap();
    assert_eq!(drawing.count(), 2);
    assert_eq!(drawing.strokes[0][1], Point { x: 4.0, y: 5.0 });
    assert_eq!(drawing.strokes[1][0], Point { x: 7.0, y: 8.0 });
}

#[test]
fn parse_reports_original_line_number() {
    let error = parse("# comment\n1,2 2,3\n\n7,8 9,x").unwrap_err();
    assert!(error.starts_with("line 4:"), "{error}");
    assert!(error.contains("9,x"), "{error}");
}

#[test]
fn parse_refuses_empty_or_degenerate_strokes() {
    assert!(parse("  \n # nothing here").is_err());
    for line in ["1,2", "1,2 1,2", "0,0 2,2 2.0,2.0 3,3"] {
        let problem = parse(line).unwrap_err();
        assert!(problem.starts_with("line 1:"), "{problem}");
    }
}

#[test]
fn travel_on_closed_triangle_excludes_home() {
    let distances = parse("20,20 60,20 20,50 20,20").unwrap().travel();
    near(distances.down, 120.0);
    near(distances.up, 0.0);
}

#[test]
fn travel_handles_open_strokes_and_two_gaps() {
    let distances = parse("0,0 3,4\n6,8 6,9\n6,9 8,9").unwrap().travel();
    near(distances.down, 8.0);
    near(distances.up, 5.0);
}

#[test]
fn svg_has_physical_scale_and_separate_paths() {
    let image = parse("1,2 3.5,4\n5,6 7,8").unwrap().svg();
    for part in [
        r#"xmlns="http://www.w3.org/2000/svg""#,
        r#"width="148mm""#,
        r#"height="105mm""#,
        r#"viewBox="0 0 148 105""#,
        r#"fill="none""#,
        r#"stroke-width="0.36""#,
        "stroke=\"",
        r#"points="1,2 3.5,4""#,
        r#"points="5,6 7,8""#,
    ] {
        assert!(image.contains(part), "missing {part}");
    }
    assert_eq!(image.matches("<polyline ").count(), 2);
    assert!(image.trim_end().ends_with("</svg>"));
}
