use std::{fmt::Display, ops};

use super::{Frame, FrameType};

impl Frame {
    pub fn abs_diff(&self, other: Frame) -> FrameType {
        self.0.abs_diff(other.0)
    }

    pub fn saturating_sub(&self, other: Frame) -> Frame {
        Frame(self.0.saturating_sub(other.0))
    }
}

impl<T: Into<i128>> ops::Add<T> for Frame {
    type Output = Frame;

    fn add(self, rhs: T) -> Self::Output {
        Frame(
            (self.0 as i128 + rhs.into())
                .try_into()
                .expect("frame index out of bounds"),
        )
    }
}

impl<T: Into<i128>> ops::Sub<T> for Frame {
    type Output = Frame;

    fn sub(self, rhs: T) -> Self::Output {
        Frame(
            (self.0 as i128 - rhs.into())
                .try_into()
                .expect("frame index out of bounds"),
        )
    }
}

impl<T: Into<i128>> ops::AddAssign<T> for Frame {
    fn add_assign(&mut self, rhs: T) {
        *self = *self + rhs
    }
}

impl<T: Into<i128>> ops::SubAssign<T> for Frame {
    fn sub_assign(&mut self, rhs: T) {
        *self = *self - rhs
    }
}

impl From<Frame> for i128 {
    fn from(value: Frame) -> Self {
        value.0 as i128
    }
}

impl From<Frame> for usize {
    fn from(value: Frame) -> Self {
        value.0 as usize
    }
}

impl TryFrom<Frame> for i32 {
    type Error = <i32 as TryFrom<FrameType>>::Error;

    fn try_from(value: Frame) -> Result<Self, Self::Error> {
        value.0.try_into()
    }
}

impl Display for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
