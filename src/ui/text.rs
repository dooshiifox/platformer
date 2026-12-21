use crate::prelude::*;

#[derive(Clone, PartialEq, Resource, Debug, Reflect)]
pub struct TextFonts {
    pub headings: FontSource,
    pub headings_italic: FontSource,
    pub body: FontSource,
}
impl TextFonts {
    pub(super) fn init(asset_server: &AssetServer) -> Self {
        let headings = asset_server
            .load("fonts/zalando/ZalandoSansExpanded-VariableFont_wght.ttf")
            .into();
        let headings_italic = asset_server
            .load("fonts/zalando/ZalandoSansExpanded-Italic-VariableFont_wght.ttf")
            .into();

        let body = asset_server
            .load("fonts/outfit/Outfit-VariableFont_wght.ttf")
            .into();

        Self {
            headings,
            headings_italic,
            body,
        }
    }

    pub fn body_xs(&self) -> TextFont {
        TextFont {
            font: self.body.clone(),
            font_size: FontSize::Px(14.),
            weight: FontWeight::BOLD,
            ..default()
        }
    }

    pub fn body_sm(&self) -> TextFont {
        TextFont {
            font: self.body.clone(),
            font_size: FontSize::Px(18.),
            weight: FontWeight::MEDIUM,
            ..default()
        }
    }

    pub fn heading(&self) -> TextFont {
        TextFont {
            font: self.headings_italic.clone(),
            font_size: FontSize::Px(30.),
            weight: FontWeight::BLACK,
            ..default()
        }
    }
}
