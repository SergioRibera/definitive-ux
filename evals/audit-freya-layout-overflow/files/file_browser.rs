use freya::prelude::*;

#[derive(Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub size: String,
}

#[derive(PartialEq)]
pub struct FileBrowser {
    pub entries: Vec<Entry>,
}

impl Component for FileBrowser {
    fn render(&self) -> impl IntoElement {
        let mut query = use_state(String::new);

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .padding(16.)
            .spacing(8.)
            // Toolbar: the search field fills, then the button follows it.
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .spacing(8.)
                    .child(
                        rect()
                            .width(Size::fill())
                            .child(Input::new(query.read().clone(), move |v| query.set(v)).placeholder("Search files")),
                    )
                    .child(Button::new().child("New folder")),
            )
            // Two panes at half width each, plus a gap.
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::fill())
                    .spacing(8.)
                    .child(
                        ScrollView::new()
                            .width(Size::percent(50.))
                            .height(Size::fill())
                            .children(self.entries.iter().map(|e| {
                                // Row: the name should grow, the size and the menu button stay at the end.
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .padding(8.)
                                    .child(rect().width(Size::flex(1.)).child(label().text(e.name.clone())))
                                    .child(label().text(e.size.clone()))
                                    .child(Button::new().child("More"))
                                    .into()
                            })),
                    )
                    .child(
                        rect()
                            .width(Size::percent(50.))
                            .height(Size::fill())
                            .child(label().text("Preview")),
                    ),
            )
            // Status bar under the panes.
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::px(28.))
                    .child(label().text(format!("{} items", self.entries.len()))),
            )
    }
}
