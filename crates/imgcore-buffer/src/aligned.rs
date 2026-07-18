use crate::errors::{ImageError, ImageResult};
use aligned_vec::AVec as RawAlignedVec;
use aligned_vec::RuntimeAlign;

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
        Self {
            inner: RawAlignedVec::new(alignment),
            alignment,
        }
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

    /// 返回向量中元素的数量。
    pub fn len(&self) -> usize {
        self.inner.len()
    }
    /// 如果向量中元素数量为 0,返回 `true`。
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    /// 返回内存对齐字节数。
    pub fn alignment(&self) -> usize {
        self.alignment
    }
    /// 将内部缓冲区作为不可变切片返回。
    pub fn as_slice(&self) -> &[T] {
        &self.inner
    }
    /// 将内部缓冲区作为可变切片返回。
    pub fn as_slice_mut(&mut self) -> &mut [T] {
        &mut self.inner
    }
    /// 返回指向缓冲区起始位置的原始指针。
    pub fn as_ptr(&self) -> *const T {
        self.inner.as_ptr()
    }

    /// 将向量大小调整为 `new_len`,多余位置填充 `value`。
    pub fn resize(&mut self, new_len: usize, value: T)
    where
        T: Clone,
    {
        self.inner.resize(new_len, value);
    }

    /// 解包,返回内部的 `RawAlignedVec<T, RuntimeAlign>`。
    pub fn into_inner(self) -> RawAlignedVec<T, RuntimeAlign> {
        self.inner
    }
}

/// 零值初始化 trait,提供类型的零值常量。
pub trait ZeroValue {
    /// 返回该类型的零值常量。
    fn zero_value() -> Self;
}
/// 为 `f32` 实现零值常量 `0.0`。
impl ZeroValue for f32 {
    fn zero_value() -> Self {
        0.0
    }
}
/// 为 `f64` 实现零值常量 `0.0`。
impl ZeroValue for f64 {
    fn zero_value() -> Self {
        0.0
    }
}
/// 为 `u8` 实现零值常量 `0`。
impl ZeroValue for u8 {
    fn zero_value() -> Self {
        0
    }
}
/// 为 `u16` 实现零值常量 `0`。
impl ZeroValue for u16 {
    fn zero_value() -> Self {
        0
    }
}
/// 为 `u32` 实现零值常量 `0`。
impl ZeroValue for u32 {
    fn zero_value() -> Self {
        0
    }
}
/// 为 `u64` 实现零值常量 `0`。
impl ZeroValue for u64 {
    fn zero_value() -> Self {
        0
    }
}

impl<T: PartialEq> PartialEq for AlignedVec<T> {
    fn eq(&self, other: &Self) -> bool {
        self.alignment == other.alignment && self.inner == other.inner
    }
}
