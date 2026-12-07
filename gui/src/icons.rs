use cosmic::widget::icon::Handle;

pub fn app_logo() -> Handle {
    cosmic::widget::icon::from_svg_bytes(include_bytes!("../resources/ma-controller.svg"))
        .symbolic(false)
}
