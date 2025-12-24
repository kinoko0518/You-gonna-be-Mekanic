mod carapassembly;
mod crub;

use bevy::prelude::*;

pub struct CrustaceanPlugin;

impl Plugin for CrustaceanPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(schedule, systems)
    }
}
