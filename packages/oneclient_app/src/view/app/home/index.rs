use freya::prelude::*;
use crate::view::app::Clusters;

#[derive(PartialEq)]
pub struct Home;
impl Component for Home {
    fn render(&self) -> impl IntoElement {
        Clusters
    }
}
