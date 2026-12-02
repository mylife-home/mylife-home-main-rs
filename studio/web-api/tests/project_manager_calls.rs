//! The designer is the only caller of these types, so what it actually puts on
//! the wire is what they have to accept.

use studio_web_api::project_manager::{MoveTemplateInstanceUiProjectCall, UiProjectCall};

#[test]
fn a_move_carries_only_the_coordinate_that_changed() {
    let one_axis = |json: &str| match serde_json::from_str::<UiProjectCall>(json).unwrap() {
        UiProjectCall::MoveTemplateInstance(MoveTemplateInstanceUiProjectCall { x, y, .. }) => {
            (x, y)
        }
        other => panic!("wrong call: {other:?}"),
    };

    assert_eq!(
        one_axis(
            r#"{"operation":"move-template-instance","viewType":"window","viewId":"win","id":"inst","y":12}"#
        ),
        (None, Some(12))
    );

    assert_eq!(
        one_axis(
            r#"{"operation":"move-template-instance","viewType":"window","viewId":"win","id":"inst","x":34}"#
        ),
        (Some(34), None)
    );

    assert_eq!(
        one_axis(
            r#"{"operation":"move-template-instance","viewType":"window","viewId":"win","id":"inst","x":34,"y":12}"#
        ),
        (Some(34), Some(12))
    );
}
