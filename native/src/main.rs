use iced::widget::{column, text};
fn main() -> iced::Result { iced::application(|| 0u8, |_: &mut u8, _: ()| {}, |_: &u8| column![text("hi")].into()).run() }
