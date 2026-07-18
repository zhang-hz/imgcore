use crate::errors::{ImageError, ImageResult};
use aligned_vec::RuntimeAlign;
use aligned_vec::AVec as RawAlignedVec;

/// 行对齐的向量,用于 32 位浮点图像像素存储。
/// 内部委托 `aligned-vec` crate。
#[derive(Debug, Clone)]
pub struct AlignedVec<T> {
    inner: RawAlignedVec<T, RuntimeAlign>,
    alignment: usize,
}

impl<T> AlignedVec<T> {
    /// 创建空向量,容量为 0。
    /// # Panics
    /// 不 panic。后续 `resize_zeroed` 时校验 alignment。
    pub fn new(alignment: usize) -> Self {
        Self { inner: RawAlignedVec::new(alignment), alignment }
    }

    /// 创建已对齐 capacity 的零填充向量。
    pub fn with_capacity_zeroed(capacity: usize, alignment: usize) -> ImageResult<Self>
    where
        T: Clone + ZeroValue,
    {
        if !alignment.is_power_of_two() {
            return Err(ImageError::AlignmentNotPowerOfTwo(alignment));
        }
        let inner = RawAlignedVec::with_capacity(alignment, capacity.max(1));
        let mut s = Self { inner, alignment };
        s.resize(capacity, T::zero_value());
        Ok(s)
    }

    pub fn len(&self) -> usize { self.inner.len() }
    pub fn is_empty(&self) -> bool { self.inner.is_empty() }
    pub fn alignment(&self) -> usize { self.alignment }
    pub fn as_slice(&self) -> &[T] { &self.inner }
    pub fn as_slice_mut(&mut self) -> &mut [T] { &mut self.inner }
    pub fn as_ptr(&self) -> *const T { self.inner.as_ptr() }

    pub fn resize(&mut self, new_len: usize, value: T)
    where T: Clone {
        self.inner.resize(new_len, value);
    }

    pub fn into_inner(self) -> RawAlignedVec<T, RuntimeAlign> {
        self.inner
    }
}

pub trait ZeroValue { fn zero_value() -> Self; }
impl ZeroValue for f32 { fn zero_value() -> Self { 0.0 } }
impl ZeroValue for f64 { fn zero_value() -> Self { 0.0 } }
impl ZeroValue for u8  { fn zero_value() -> Self { 0 } }
impl ZeroValue for u16 { fn zero_value() -> Self { 0 } }
impl ZeroValue for u32 { fn zero_value() -> Self { 0 } }
impl ZeroValue for u64 { fn zero_value() -> Self { 0 } }

impl<T: PartialEq> PartialEq for AlignedVec<T> {
    fn eq(&self, other: &Self) -> bool {
        self.alignment == other.alignment && self.inner == other.inner
    }
}
