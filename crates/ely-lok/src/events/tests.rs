use super::*;

#[test]
fn formula_callbacks_keep_their_geometry_together() {
    let mut slot = Slot::default();
    record(
        &mut slot,
        CURSOR,
        r#"{"rectangle":"999,888,0,292","relrect":"317,15,0,292","refpoint":"6373,29160"}"#,
    );
    record(
        &mut slot,
        SELECTION,
        "402,0,157,292;600,0,30,292::6373,29160",
    );
    let batch = slot.drain();
    assert!(batch.faults.is_empty(), "{:?}", batch.faults);
    assert_eq!(batch.cursor, Some((317, 15, 0, 292)));
    assert_eq!(batch.selection, [(402, 0, 157, 292), (600, 0, 30, 292)]);
    assert_eq!(batch.text.cursor, Some((6373, 29160)));
    assert_eq!(batch.text.selection, Some((6373, 29160)));
    assert_eq!(
        slot.drain().text,
        batch.text,
        "anchors persist with the snapshot"
    );

    let text = TextAnchors::unpack(&mut crate::ipc::Unpack::new(
        &batch.text.pack(crate::ipc::Pack::new()).bytes(),
    ))
    .unwrap();
    assert_eq!(text, batch.text);

    record(
        &mut slot,
        CURSOR,
        r#"{"rectangle":"10,20,0,30","viewId":"0"}"#,
    );
    record(&mut slot, SELECTION, "10,20,30,40");
    assert_eq!(
        slot.batch.text,
        TextAnchors::default(),
        "legacy text drops the anchors"
    );
    assert_eq!(slot.batch.cursor, Some((10, 20, 0, 30)));
    record(&mut slot, CURSOR, "EMPTY");
    record(&mut slot, SELECTION, "");
    assert!(slot.batch.cursor.is_none());
    assert!(slot.batch.selection.is_empty());
    assert!(slot.batch.faults.is_empty());
}

#[test]
fn malformed_formula_geometry_is_reported_and_cleared() {
    let mut slot = Slot::default();
    record(
        &mut slot,
        CURSOR,
        r#"{"relrect":"1,2,0,4","refpoint":"5,6"}"#,
    );
    record(&mut slot, SELECTION, "1,2,3,4::5,6");
    record(
        &mut slot,
        CURSOR,
        r#"{"relrect":"1,2,0,4","refpoint":"broken"}"#,
    );
    record(&mut slot, SELECTION, "1,2,3,4::broken");
    assert_eq!(slot.batch.faults.len(), 2);
    assert!(slot.batch.cursor.is_none());
    assert!(slot.batch.selection.is_empty());
    assert_eq!(slot.batch.text, TextAnchors::default());
}

/// A new formula's first report is Writer's far-away place.
#[test]
fn an_object_not_laid_out_is_told_with_its_place() {
    let mut slot = Slot {
        text: true,
        ..Slot::default()
    };
    let told = |at: &str| format!(r#"{at}, 1640, 568, 0, {{"id":"1", "isMathObject": true}}"#);
    let far = "2147463647, 2147463647";
    record(&mut slot, GRAPHIC, &told(far));
    assert_eq!((slot.batch.graphic, slot.batch.formula), (None, true));
    assert!(slot.batch.object, "selected without a place");
    record(&mut slot, GRAPHIC, &told("1418, 1418"));
    assert_eq!(slot.batch.graphic, Some((1418, 1418, 1640, 568)));
    record(&mut slot, GRAPHIC, &told(far));
    assert_eq!(slot.batch.graphic, Some((1418, 1418, 1640, 568)));
    let begins = format!(r#"{far}, 1640, 568, "INPLACE""#);
    record(&mut slot, GRAPHIC, &begins);
    assert!(slot.batch.in_place && slot.batch.formula);
    record(&mut slot, GRAPHIC, "INPLACE EXIT");
    assert!(slot.batch.object, "Writer keeps it selected");
    record(&mut slot, GRAPHIC, "EMPTY");
    assert_eq!((slot.batch.graphic, slot.batch.formula), (None, false));
    assert!(!slot.batch.in_place && slot.batch.faults.is_empty());
    assert!(!slot.batch.object);
    record(&mut slot, GRAPHIC, &begins);
    assert!(slot.batch.object, "its start alone selects it");
    record(&mut slot, GRAPHIC, "1,2,x,4");
    assert!(!slot.batch.object, "an unreadable frame is none");
}

/// Only Writer reports objects not laid out.
#[test]
fn a_sheets_object_always_has_its_place() {
    let mut slot = Slot::default();
    record(&mut slot, GRAPHIC, "2147463647, 5, 1640, 568, 0");
    assert_eq!(slot.batch.graphic, Some((2147463647, 5, 1640, 568)));
    assert!(slot.batch.object);
    record(&mut slot, GRAPHIC, "INPLACE EXIT");
    assert_eq!((slot.batch.object, slot.batch.graphic), (false, None));
}

/// Return opens it before its place is known.
#[test]
fn a_formula_not_laid_out_opens_on_return() {
    let id = u64::MAX - 270;
    let mut slot = Slot {
        text: true,
        ..Slot::default()
    };
    let far = r#"2147463647, 2147463647, 1640, 568, 0, {"id":"1", "isMathObject": true}"#;
    record(&mut slot, GRAPHIC, far);
    locked().insert(id, slot);
    let (pressed, opened) = (
        press_formula(id, (2147463700, 2147463700), 2),
        open_formula(id),
    );
    let (held, copied) = (picked(id), object(id));
    let batch = locked().remove(&id).expect("the slot").batch;
    assert!(held && copied, "keys and a copy go to it");
    assert!(!pressed && opened, "pressed {pressed}, opened {opened}");
    assert_eq!(batch.opened, 1);
}

#[test]
fn an_unreadable_rectangle_is_reported_never_swallowed() {
    let mut slot = Slot::default();
    record(&mut slot, INVALIDATE_TILES, "EMPTY");
    assert!(
        slot.batch.faults.is_empty() && slot.batch.all,
        "EMPTY means all"
    );
    let mut slot = Slot::default();
    record(&mut slot, INVALIDATE_TILES, "1,2,x,4");
    assert!(slot.batch.all, "an unreadable invalidation still redraws");
    record(&mut slot, CELL_CURSOR, "1,2,3");
    assert!(slot.batch.cell.cursor.is_none());
    let mark = r#"{"marks":[{"rectangle":"1,2,y,4","color":"ff0000","part":"0"}]}"#;
    record(&mut slot, REFERENCE_MARKS, mark);
    assert_eq!(slot.batch.faults.len(), 3, "{:?}", slot.batch.faults);
}

#[test]
fn replace_all_counts_come_only_from_search_results() {
    let counted = r#"{"commandName":".uno:ExecuteSearch","success":true,"result":{"type":"long","value":"3"}}"#;
    assert_eq!(replaced_of(counted), Some(3));
    let found =
        r#"{"commandName":".uno:ExecuteSearch","success":true,"result":{"type":"boolean"}}"#;
    assert_eq!(replaced_of(found), None, "a plain find is no report");
    let other =
        r#"{"commandName":".uno:Save","success":true,"result":{"type":"long","value":"3"}}"#;
    assert_eq!(
        replaced_of(other),
        None,
        "another command's number is no count"
    );
    let mut slot = Slot::default();
    record(&mut slot, RESULT, counted);
    assert_eq!(slot.batch.replaced, (1, 3));
    assert_eq!(slot.result, Some((".uno:ExecuteSearch".to_string(), true)));
}
