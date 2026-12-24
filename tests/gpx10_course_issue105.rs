// Regression tests for issue #105: GPX 1.0 trackpoints may carry a `<course>`
// element (course over ground, in degrees). The GPX 1.0 schema allows it
// between `<time>` and `<speed>`; other versions and waypoint tags do not.

fn read(xml: &str) -> Result<gpx::Gpx, gpx::errors::GpxError> {
    gpx::read(xml.as_bytes())
}

fn expect_ok(case: &str, xml: &str) -> gpx::Gpx {
    match read(xml) {
        Ok(gpx) => gpx,
        Err(err) => panic!("{case}: expected gpx::read to succeed, got error: {err:?}"),
    }
}

fn expect_invalid_child(case: &str, xml: &str, offending: &str) {
    match read(xml) {
        Ok(_) => panic!("{case}: expected gpx::read to fail, but it succeeded"),
        Err(gpx::errors::GpxError::InvalidChildElement(element, "waypoint")) => {
            assert_eq!(element, offending, "{case}: unexpected offending element");
        }
        Err(err) => {
            panic!("{case}: expected InvalidChildElement({offending:?}, \"waypoint\"), got {err:?}")
        }
    }
}

fn first_waypoint<'a>(gpx: &'a gpx::Gpx, case: &str) -> &'a gpx::Waypoint {
    gpx.tracks
        .first()
        .unwrap_or_else(|| panic!("{case}: expected at least one track"))
        .segments
        .first()
        .unwrap_or_else(|| panic!("{case}: expected at least one segment"))
        .points
        .first()
        .unwrap_or_else(|| panic!("{case}: expected at least one trackpoint"))
}

fn write(gpx: &gpx::Gpx) -> Result<String, gpx::errors::GpxError> {
    let mut buffer = Vec::new();
    gpx::write(gpx, &mut buffer)?;
    Ok(String::from_utf8(buffer).expect("GPX writer should emit UTF-8"))
}

fn gpx10_trackpoint(course: &str) -> String {
    format!(
        r#"<gpx version="1.0" creator="gpx-tests" xmlns="http://www.topografix.com/GPX/1/0">
  <trk><trkseg><trkpt lat="0.0" lon="0.0"><course>{course}</course></trkpt></trkseg></trk>
</gpx>"#
    )
}

#[test]
fn gpx10_trackpoint_with_course_parses_speed() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.0" creator="gpx-tests"
     xmlns="http://www.topografix.com/GPX/1/0"
     xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
     xsi:schemaLocation="http://www.topografix.com/GPX/1/0 http://www.topografix.com/GPX/1/0/gpx.xsd">
  <trk>
    <name>synthetic course track</name>
    <trkseg>
      <trkpt lat="0.0" lon="0.0">
        <ele>0.0</ele>
        <time>2024-01-01T00:00:00Z</time>
        <course>123.5</course>
        <speed>3.5</speed>
      </trkpt>
    </trkseg>
  </trk>
</gpx>
"#;

    let gpx = expect_ok("GPX 1.0 trkpt with course", xml);
    let waypoint = first_waypoint(&gpx, "GPX 1.0 trkpt with course");

    assert_eq!(waypoint.course, Some(123.5));
    assert_eq!(
        waypoint.speed,
        Some(3.5),
        "GPX 1.0 trkpt with <course> should still parse <speed>3.5</speed>"
    );
}

#[test]
fn gpx10_trackpoint_without_course_parses_speed() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.0" creator="gpx-tests"
     xmlns="http://www.topografix.com/GPX/1/0">
  <trk>
    <name>synthetic plain track</name>
    <trkseg>
      <trkpt lat="0.0" lon="0.0">
        <ele>0.0</ele>
        <time>2024-01-01T00:00:00Z</time>
        <speed>3.5</speed>
      </trkpt>
    </trkseg>
  </trk>
</gpx>
"#;

    let gpx = expect_ok("GPX 1.0 trkpt without course", xml);
    let waypoint = first_waypoint(&gpx, "GPX 1.0 trkpt without course");

    assert_eq!(waypoint.course, None);
    assert_eq!(
        waypoint.speed,
        Some(3.5),
        "GPX 1.0 trkpt without <course> should still parse <speed>3.5</speed>"
    );
}

#[test]
fn gpx11_trackpoint_with_course_is_rejected() {
    // <speed> is not a core GPX 1.1 element either, so it is left out to keep
    // the rejection attributable to <course> alone.
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.1" creator="gpx-tests"
     xmlns="http://www.topografix.com/GPX/1/1">
  <trk>
    <name>synthetic 1.1 course track</name>
    <trkseg>
      <trkpt lat="0.0" lon="0.0">
        <ele>0.0</ele>
        <time>2024-01-01T00:00:00Z</time>
        <course>123.5</course>
      </trkpt>
    </trkseg>
  </trk>
</gpx>
"#;

    expect_invalid_child("GPX 1.1 trkpt with course", xml, "course");
}

#[test]
fn gpx10_standalone_waypoint_with_course_is_rejected() {
    // <course> is legal on a GPX 1.0 trkpt but not on its wpt/rtept cousins,
    // which share the waypoint child-element guard.
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.0" creator="gpx-tests"
     xmlns="http://www.topografix.com/GPX/1/0">
  <wpt lat="0.0" lon="0.0">
    <ele>0.0</ele>
    <time>2024-01-01T00:00:00Z</time>
    <course>123.5</course>
  </wpt>
</gpx>
"#;

    expect_invalid_child("GPX 1.0 wpt with course", xml, "course");
}

#[test]
fn gpx10_route_point_with_course_is_rejected() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.0" creator="gpx-tests"
     xmlns="http://www.topografix.com/GPX/1/0">
  <rte>
    <name>synthetic course route</name>
    <rtept lat="0.0" lon="0.0">
      <ele>0.0</ele>
      <time>2024-01-01T00:00:00Z</time>
      <course>123.5</course>
    </rtept>
  </rte>
</gpx>
"#;

    expect_invalid_child("GPX 1.0 rtept with course", xml, "course");
}

#[test]
fn unknown_core_element_is_rejected() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.0" creator="gpx-tests"
     xmlns="http://www.topografix.com/GPX/1/0">
  <trk>
    <name>synthetic unknown element track</name>
    <trkseg>
      <trkpt lat="0.0" lon="0.0">
        <ele>0.0</ele>
        <time>2024-01-01T00:00:00Z</time>
        <not_a_gpx_element>1.0</not_a_gpx_element>
        <speed>3.5</speed>
      </trkpt>
    </trkseg>
  </trk>
</gpx>
"#;

    expect_invalid_child(
        "GPX 1.0 trkpt with unknown core element",
        xml,
        "not_a_gpx_element",
    );
}

#[test]
fn gpx10_course_boundaries_are_inclusive() {
    for (text, expected) in [("0.0", 0.0), ("360.0", 360.0)] {
        let gpx = expect_ok("GPX 1.0 course boundary", &gpx10_trackpoint(text));
        assert_eq!(
            first_waypoint(&gpx, "GPX 1.0 course boundary").course,
            Some(expected)
        );
    }
}

#[test]
fn gpx10_course_out_of_bounds_is_rejected() {
    for expected in [-0.1, 360.1] {
        let xml = gpx10_trackpoint(&expected.to_string());
        match read(&xml) {
            Err(gpx::errors::GpxError::CourseOutOfBoundsError(actual)) => {
                assert_eq!(actual, expected);
            }
            result => panic!("expected CourseOutOfBoundsError({expected}), got {result:?}"),
        }
    }
}

#[test]
fn gpx10_course_write_read_roundtrip_preserves_order() {
    let gpx = expect_ok(
        "GPX 1.0 course roundtrip",
        r#"<gpx version="1.0" creator="gpx-tests" xmlns="http://www.topografix.com/GPX/1/0">
  <trk><trkseg><trkpt lat="0.0" lon="0.0">
    <time>2024-01-01T00:00:00Z</time>
    <course>123.5</course>
    <speed>3.5</speed>
  </trkpt></trkseg></trk>
</gpx>"#,
    );
    let xml = write(&gpx).unwrap();
    let time = xml.find("<time>").unwrap();
    let course = xml.find("<course>").unwrap();
    let speed = xml.find("<speed>").unwrap();
    assert!(time < course && course < speed, "{xml}");

    let reread = read(&xml).unwrap();
    let original = first_waypoint(&gpx, "GPX 1.0 course roundtrip");
    let written = first_waypoint(&reread, "GPX 1.0 course roundtrip");
    assert_eq!(written.time, original.time);
    assert_eq!(written.course, Some(123.5));
    assert_eq!(written.speed, Some(3.5));
}

#[test]
fn gpx10_course_writer_rejects_out_of_bounds() {
    let mut gpx = expect_ok("GPX 1.0 writer course", &gpx10_trackpoint("123.5"));
    for expected in [-0.1, 360.1] {
        gpx.tracks[0].segments[0].points[0].course = Some(expected);
        match write(&gpx) {
            Err(gpx::errors::GpxError::CourseOutOfBoundsError(actual)) => {
                assert_eq!(actual, expected);
            }
            result => panic!("expected CourseOutOfBoundsError({expected}), got {result:?}"),
        }
    }
}

#[test]
fn course_is_omitted_for_unsupported_writer_contexts() {
    let mut point = gpx::Waypoint::new(geo_types::Point::new(0.0, 0.0));
    point.course = Some(123.5);

    let mut gpx11 = gpx::Gpx::new(gpx::GpxVersion::Gpx11);
    gpx11.tracks.push(gpx::Track {
        segments: vec![gpx::TrackSegment {
            points: vec![point.clone()],
        }],
        ..Default::default()
    });
    let xml = write(&gpx11).unwrap();
    assert!(!xml.contains("<course>"));
    let reread = read(&xml).unwrap();
    assert_eq!(first_waypoint(&reread, "GPX 1.1 writer").course, None);

    let mut gpx10 = gpx::Gpx::new(gpx::GpxVersion::Gpx10);
    gpx10.waypoints.push(point.clone());
    gpx10.routes.push(gpx::Route {
        points: vec![point],
        ..Default::default()
    });
    let xml = write(&gpx10).unwrap();
    assert!(!xml.contains("<course>"));
    let reread = read(&xml).unwrap();
    assert_eq!(reread.waypoints[0].course, None);
    assert_eq!(reread.routes[0].points[0].course, None);
}

#[test]
fn invalid_course_values_are_rejected() {
    for course in ["NaN", "inf", "-inf", "not-a-number", ""] {
        assert!(
            read(&gpx10_trackpoint(course)).is_err(),
            "course {course:?} should be rejected"
        );
    }
}
