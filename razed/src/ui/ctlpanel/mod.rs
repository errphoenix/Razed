use gui::{declare::UiPanel, look::LookId, slider_callback, text_contents};

pub mod damage;
pub mod ground;
pub mod profile;

use crate::simulation::settings::{
    GfxGamma, PROP_ID_DBG_DRAW_CAGE, PROP_ID_DBG_DRAW_LATTICE, PROP_ID_DBG_SHADING_BIAS_METAL,
    PROP_ID_DBG_SHADING_BIAS_ROUGH, PROP_ID_DBG_SHADING_MODE, PROP_ID_DISPLAY_VSYNC,
    PROP_ID_GFX_GAMMA, ShadingMode,
};

pub use super::*;

pub fn root(system: &mut InterfaceSystem, root: WidgetId, resolution: Resolution) -> WidgetId {
    UiPanel::new(resolution)
        .with_parent(root)
        .with_offset((8.0, 500.0))
        .with_size((420.0, 280.0))
        .with_padding(crate::ui::DEV_PANEL_PADDING)
        .builder(|mut stack, props| {
            stack.panel(|pane_toggles| {
                pane_toggles
                    .with_look(LookId::ZEROED)
                    .with_flex_row_layout()
                    .builder(|mut stack, props| {
                        stack.panel(|pane_labels| {
                            pane_labels
                                .with_look(LookId::ZEROED)
                                .builder(|mut stack, props| {
                                    stack.text_literal("V-Sync");
                                    stack.text_literal("See Lattice");
                                    stack.text_literal("See Deform Grid");
                                    props
                                })
                        });
                        stack.panel(|pane_boxes| {
                            pane_boxes
                                .with_look(LookId::ZEROED)
                                .builder(|mut stack, props| {
                                    stack.checkbox_synced(PROP_ID_DISPLAY_VSYNC);
                                    stack.checkbox_synced(PROP_ID_DBG_DRAW_LATTICE);
                                    stack.checkbox_synced(PROP_ID_DBG_DRAW_CAGE);
                                    props
                                })
                        });
                        props
                    })
            });

            stack.slider(|slider| {
                slider.with_padding((0.0, 8.0)).builder(|mut stack, props| {
                    stack.text_from(text_contents!(
                        "graphics.gamma = ",
                        |PROP_ID_GFX_GAMMA: v_gamma| {
                            let norm = v_gamma.as_float().unwrap_or_default();
                            EnvValue::Float(GfxGamma::from_normalized(norm))
                        }
                    ));
                    props
                        .with_starting_value(GfxGamma::DEFAULT_NORMALIZED)
                        .with_sync_handle(PROP_ID_GFX_GAMMA)
                        .with_callback(slider_callback!(copy PROP_ID_GFX_GAMMA))
                })
            });

            stack.slider(|slider| {
                slider.with_padding((0.0, 8.0)).builder(|mut stack, props| {
                    stack.text_from(text_contents!(
                        "shading.bias.roughness = ",
                        PROP_ID_DBG_SHADING_BIAS_ROUGH
                    ));
                    props
                        .with_starting_value(0.0)
                        .with_scroll_step(0.01)
                        .with_sync_handle(PROP_ID_DBG_SHADING_BIAS_ROUGH)
                        .with_callback(slider_callback!(copy PROP_ID_DBG_SHADING_BIAS_ROUGH))
                })
            });
            stack.slider(|slider| {
                slider.with_padding((0.0, 8.0)).builder(|mut stack, props| {
                    stack.text_from(text_contents!(
                        "shading.bias.metallic = ",
                        PROP_ID_DBG_SHADING_BIAS_METAL
                    ));
                    props
                        .with_starting_value(0.0)
                        .with_scroll_step(0.01)
                        .with_sync_handle(PROP_ID_DBG_SHADING_BIAS_METAL)
                        .with_callback(slider_callback!(copy PROP_ID_DBG_SHADING_BIAS_METAL))
                })
            });
            stack.dropdown_enum::<ShadingMode>(PROP_ID_DBG_SHADING_MODE);
            props.with_floating(FloatGrabArea::top(20.0))
        })
        .apply(system)
}
