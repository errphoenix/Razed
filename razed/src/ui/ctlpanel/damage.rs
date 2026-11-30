use ethel::Resolution;
use gui::{
    ContentAlignment, EnvValue, FloatGrabArea, InterfaceSystem, TextOptions, WidgetId,
    declare::UiPanel, look::LookId, slider_callback, text_contents,
};

use crate::simulation::settings::{
    DamageRadius, DamageStrength, PROP_ID_DAMAGE_RADIUS, PROP_ID_DAMAGE_STRENGTH,
    PROP_ID_DAMAGE_TOGGLE,
};

pub fn root(system: &mut InterfaceSystem, root: WidgetId, resolution: Resolution) -> WidgetId {
    UiPanel::new(resolution)
        .with_parent(root)
        .with_size((256.0, 480.0))
        .with_offset((532.0, 512.0))
        .with_padding(crate::ui::DEV_PANEL_PADDING)
        .builder(|mut stack, props| {
            stack.panel(|title_box| {
                title_box
                    .with_look(LookId::ZEROED)
                    .with_flex_column_layout()
                    .with_padding((0.0, 26.0))
                    .builder(|mut stack, props| {
                        stack.text_from_options(
                            TextOptions::from_literal("Damage Options").with_font_size(28.0),
                        );
                        props
                    })
            });
            stack.panel(|panel| {
                panel
                    .with_look(LookId::ZEROED)
                    .with_flex_column_layout()
                    .builder(|mut stack, props| {
                        stack.text_literal("Damage mode toggle =");
                        stack.checkbox_synced(PROP_ID_DAMAGE_TOGGLE);
                        props
                    })
            });
            stack.panel(|panel| {
                panel
                    .with_look(LookId::ZEROED)
                    .with_size((120.0, 320.0))
                    .with_flex_column_layout()
                    .with_flex_justify_content(ContentAlignment::SpaceEvenly)
                    .builder(|mut stack, props| {
                        stack.panel(|radius_panel| {
                            radius_panel
                                .with_look(LookId::ZEROED)
                                .with_flex_row_layout()
                                .builder(|mut stack, props| {
                                    stack.slider(|radius_slider| {
                                        radius_slider.with_size((22.0, 300.0)).builder(
                                            |_, props| {
                                                props
                                                .with_vertical(true)
                                                .with_sync_handle(PROP_ID_DAMAGE_RADIUS)
                                                .with_callback(
                                                    slider_callback!(copy PROP_ID_DAMAGE_RADIUS),
                                                )
                                            },
                                        )
                                    });
                                    stack.text_from(text_contents!(
                                        "Radius = ",
                                        |PROP_ID_DAMAGE_RADIUS: v_norm| {
                                            let norm = v_norm.as_float().unwrap_or_default();
                                            EnvValue::Float(DamageRadius::from_normalized(norm))
                                        }
                                    ));
                                    props
                                })
                        });
                        stack.panel(|strength_panel| {
                            strength_panel
                                .with_look(LookId::ZEROED)
                                .with_flex_row_layout()
                                .builder(|mut stack, props| {
                                    stack.slider(|strength_slider| {
                                        strength_slider.with_size((22.0, 300.0)).builder(
                                            |_, props| {
                                                props
                                                .with_vertical(true)
                                                .with_sync_handle(PROP_ID_DAMAGE_STRENGTH)
                                                .with_callback(
                                                    slider_callback!(copy PROP_ID_DAMAGE_STRENGTH),
                                                )
                                            },
                                        )
                                    });
                                    stack.text_from(text_contents!(
                                        "Power = ",
                                        |PROP_ID_DAMAGE_STRENGTH: v_norm| {
                                            let norm = v_norm.as_float().unwrap_or_default();
                                            EnvValue::Float(DamageStrength::from_normalized(norm))
                                        }
                                    ));
                                    props
                                })
                        });
                        props
                    })
            });
            props.with_floating(FloatGrabArea::top(20.0))
        })
        .apply(system)
}
