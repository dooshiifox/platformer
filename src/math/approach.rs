use crate::prelude::*;

pub trait Approach<Target = Self, Delta = f32> {
    /// Approach `target` by at most `max_delta`
    fn approach(self, target: Target, max_delta: Delta) -> Self;
}

impl Approach for f32 {
    fn approach(self, target: Self, max_delta: f32) -> Self {
        if self > target {
            (self - max_delta).max(target)
        } else {
            (self + max_delta).min(target)
        }
    }
}
impl Approach for Vec2 {
    fn approach(self, target: Self, max_delta: f32) -> Self {
        let offset = target - self;
        let current_length = offset.length();
        let new_length = current_length.approach(0., max_delta);
        let percentage = 1. - (new_length / current_length).max(0.);
        self.interpolate_stable(&target, percentage)
    }
}

#[cfg(test)]
mod test {
    use avian2d::parry::math::ComplexField;
    use bevy::math::vec2;

    use crate::prelude::Approach;

    #[test]
    fn test_f32() {
        assert_eq!(0.3_f32.approach(1.0, 3.0), 1.0);
        assert_eq!(0.3_f32.approach(9.0, 3.0), 3.3);
        assert_eq!(0.0_f32.approach(10.0, 3.0), 3.0);
        assert_eq!(0.0_f32.approach(0.0, 3.0), 0.0);
        assert_eq!(0.0_f32.approach(10.0, 0.0), 0.0);
        assert_eq!(9_f32.approach(5.0, 3.0), 6.0);

        assert_eq!(
            9_f32.approach(5.0, -3.0),
            12.0,
            "negative approach should push away"
        );
        assert_eq!(5_f32.approach(9.0, -3.0), 2.0);
        assert_eq!((-5_f32).approach(-9.0, -3.0), -2.0);
        assert_eq!((-5_f32).approach(9.0, -3.0), -8.0);
        assert_eq!((-5_f32).approach(-9.0, 3.0), -8.0);
    }

    #[test]
    fn test_vec2() {
        assert_eq!(
            vec2(0., 0.).approach(vec2(5., 5.), 3.0),
            vec2(4.5.sqrt(), 4.5.sqrt())
        );

        assert_eq!(
            vec2(-5., 2.).approach(vec2(5., -10.), 3.0),
            vec2(-3.0794468, -0.30466413)
        );

        assert_eq!(vec2(-5., 2.).approach(vec2(5., -10.), 30.0), vec2(5., -10.));
        assert_eq!(vec2(-5., 2.).approach(vec2(5., -10.), 0.0), vec2(-5., 2.));
    }
}
