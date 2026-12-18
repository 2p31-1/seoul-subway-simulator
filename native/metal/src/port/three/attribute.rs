use super::{Matrix3, Matrix4, Vector3};
use crate::js;
use std::cell::{Cell, Ref, RefCell, RefMut};
use std::rc::Rc;

/// A typed array. Numbers are stored with the conversion of JavaScript:
/// integers wrap, and only `U8Clamped` saturates.
#[derive(Clone, Debug, PartialEq)]
pub enum TypedArray {
    F32(Vec<f32>),
    F64(Vec<f64>),
    U32(Vec<u32>),
    I32(Vec<i32>),
    U16(Vec<u16>),
    I16(Vec<i16>),
    U8(Vec<u8>),
    U8Clamped(Vec<u8>),
    I8(Vec<i8>),
}
macro_rules! each {
    ($array:expr, $v:ident => $body:expr) => {
        match $array {
            TypedArray::F32($v) => $body,
            TypedArray::F64($v) => $body,
            TypedArray::U32($v) => $body,
            TypedArray::I32($v) => $body,
            TypedArray::U16($v) => $body,
            TypedArray::I16($v) => $body,
            TypedArray::U8($v) => $body,
            TypedArray::U8Clamped($v) => $body,
            TypedArray::I8($v) => $body,
        }
    };
}
fn clamped(x: f64) -> u8 {
    // ToUint8Clamp rounds halves to even; the cast maps NaN to 0.
    x.clamp(0., 255.).round_ties_even() as u8
}
impl TypedArray {
    pub fn len(&self) -> usize {
        each!(self, v => v.len())
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// NaN past the end, where JavaScript reads `undefined`.
    pub fn get(&self, i: usize) -> f64 {
        each!(self, v => v.get(i).map_or(f64::NAN, |x| *x as f64))
    }
    /// Writes past the end are ignored.
    pub fn set(&mut self, i: usize, x: f64) {
        if i >= self.len() {
            return;
        }
        match self {
            Self::F32(v) => v[i] = x as f32,
            Self::F64(v) => v[i] = x,
            Self::U32(v) => v[i] = js::to_uint32(x),
            Self::I32(v) => v[i] = js::to_int32(x),
            Self::U16(v) => v[i] = js::to_int32(x) as u16,
            Self::I16(v) => v[i] = js::to_int32(x) as i16,
            Self::U8(v) => v[i] = js::to_int32(x) as u8,
            Self::U8Clamped(v) => v[i] = clamped(x),
            Self::I8(v) => v[i] = js::to_int32(x) as i8,
        }
    }
    /// `new this.constructor(n)`.
    pub fn zeros_like(&self, n: usize) -> Self {
        match self {
            Self::F32(_) => Self::F32(vec![0.; n]),
            Self::F64(_) => Self::F64(vec![0.; n]),
            Self::U32(_) => Self::U32(vec![0; n]),
            Self::I32(_) => Self::I32(vec![0; n]),
            Self::U16(_) => Self::U16(vec![0; n]),
            Self::I16(_) => Self::I16(vec![0; n]),
            Self::U8(_) => Self::U8(vec![0; n]),
            Self::U8Clamped(_) => Self::U8Clamped(vec![0; n]),
            Self::I8(_) => Self::I8(vec![0; n]),
        }
    }
    /// `new this.constructor(numbers)`.
    pub fn filled_like(&self, numbers: &[f64]) -> Self {
        let mut out = self.zeros_like(numbers.len());
        for (i, x) in numbers.iter().enumerate() {
            out.set(i, *x);
        }
        out
    }
    /// The name in the scene packet format.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::F32(_) => "f32",
            Self::F64(_) => "f64",
            Self::U32(_) => "u32",
            Self::I32(_) => "i32",
            Self::U16(_) => "u16",
            Self::I16(_) => "i16",
            Self::U8(_) | Self::U8Clamped(_) => "u8",
            Self::I8(_) => "i8",
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        each!(self, v => v.iter().flat_map(|x| x.to_le_bytes()).collect())
    }
    /// `getNormalizationScale`.
    fn scale(&self) -> Option<f64> {
        Some(match self {
            Self::U32(_) => 4294967295.,
            Self::U16(_) => 65535.,
            Self::U8(_) | Self::U8Clamped(_) => 255.,
            Self::I32(_) => 2147483647.,
            Self::I16(_) => 32767.,
            Self::I8(_) => 127.,
            Self::F32(_) | Self::F64(_) => return None,
        })
    }
}
impl From<Vec<f32>> for TypedArray {
    fn from(v: Vec<f32>) -> Self {
        Self::F32(v)
    }
}
impl From<Vec<u8>> for TypedArray {
    fn from(v: Vec<u8>) -> Self {
        Self::U8(v)
    }
}

/// The array behind one attribute, or several when it is interleaved.
#[derive(Debug)]
pub struct Buffer {
    array: RefCell<TypedArray>,
    /// Components from one element to the next.
    pub stride: usize,
    pub version: Cell<u32>,
    pub dynamic: Cell<bool>,
    /// `addUpdateRange(start, count)`, in components.
    pub update_ranges: RefCell<Vec<(usize, usize)>>,
}

/// `T.BufferAttribute`, `InstancedBufferAttribute` and
/// `InterleavedBufferAttribute`. A shared handle.
#[derive(Clone, Debug)]
pub struct BufferAttribute {
    pub data: Rc<Buffer>,
    pub item_size: usize,
    pub offset: usize,
    pub normalized: bool,
    /// `meshPerAttribute` of an instanced attribute.
    pub instanced: Option<u32>,
    pub interleaved: bool,
}

/// `new T.Float32BufferAttribute(numbers, itemSize)`.
#[allow(non_snake_case)]
pub fn Float32BufferAttribute(numbers: &[f64], item_size: usize) -> BufferAttribute {
    BufferAttribute::new(TypedArray::F32(numbers.iter().map(|x| *x as f32).collect()), item_size)
}
/// `new T.InstancedBufferAttribute(array, itemSize)`.
#[allow(non_snake_case)]
pub fn InstancedBufferAttribute(array: impl Into<TypedArray>, item_size: usize) -> BufferAttribute {
    BufferAttribute { instanced: Some(1), ..BufferAttribute::new(array, item_size) }
}
/// `new T.InterleavedBuffer(array, stride)`, to be split by `interleaved`.
#[allow(non_snake_case)]
pub fn InterleavedBuffer(array: impl Into<TypedArray>, stride: usize) -> Rc<Buffer> {
    Rc::new(Buffer {
        array: RefCell::new(array.into()),
        stride,
        version: Cell::new(0),
        dynamic: Cell::new(false),
        update_ranges: RefCell::default(),
    })
}
/// `new T.InterleavedBufferAttribute(buffer, itemSize, offset, normalized)`.
#[allow(non_snake_case)]
pub fn InterleavedBufferAttribute(data: &Rc<Buffer>, item_size: usize, offset: usize, normalized: bool) -> BufferAttribute {
    BufferAttribute { data: data.clone(), item_size, offset, normalized, instanced: None, interleaved: true }
}

impl BufferAttribute {
    pub fn new(array: impl Into<TypedArray>, item_size: usize) -> Self {
        Self {
            data: InterleavedBuffer(array, item_size),
            item_size,
            offset: 0,
            normalized: false,
            instanced: None,
            interleaved: false,
        }
    }
    /// With the `normalized` argument set.
    pub fn normalized(array: impl Into<TypedArray>, item_size: usize) -> Self {
        Self { normalized: true, ..Self::new(array, item_size) }
    }
    /// The same handle, not an equal one.
    pub fn is(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.data, &other.data) && self.offset == other.offset
    }
    /// JavaScript's `.clone()`, which copies the numbers. An interleaved
    /// attribute comes out on its own array.
    pub fn dup(&self) -> Self {
        let array = if self.interleaved { self.flat() } else { self.array().clone() };
        let out = Self {
            instanced: self.instanced,
            normalized: self.normalized,
            ..Self::new(array, self.item_size)
        };
        out.data.dynamic.set(self.data.dynamic.get());
        out
    }
    /// The values of this attribute alone, without the stride.
    pub fn flat(&self) -> TypedArray {
        let a = self.array();
        let mut out = a.zeros_like(self.count() * self.item_size);
        for i in 0..self.count() {
            for j in 0..self.item_size {
                out.set(i * self.item_size + j, a.get(i * self.data.stride + self.offset + j));
            }
        }
        out
    }
    pub fn count(&self) -> usize {
        self.data.array.borrow().len() / self.data.stride
    }
    pub fn array(&self) -> Ref<'_, TypedArray> {
        self.data.array.borrow()
    }
    pub fn array_mut(&self) -> RefMut<'_, TypedArray> {
        self.data.array.borrow_mut()
    }
    /// The `Float32Array`. Panics for another type.
    pub fn f32(&self) -> Ref<'_, Vec<f32>> {
        Ref::map(self.array(), |a| match a {
            TypedArray::F32(v) => v,
            _ => panic!("not a Float32Array"),
        })
    }
    pub fn f32_mut(&self) -> RefMut<'_, Vec<f32>> {
        RefMut::map(self.array_mut(), |a| match a {
            TypedArray::F32(v) => v,
            _ => panic!("not a Float32Array"),
        })
    }
    /// `needsUpdate = true`.
    pub fn needs_update(&self) {
        self.data.version.set(self.data.version.get() + 1);
    }
    pub fn version(&self) -> u32 {
        self.data.version.get()
    }
    /// `setUsage(T.DynamicDrawUsage)`.
    pub fn set_dynamic(&self) -> &Self {
        self.data.dynamic.set(true);
        self
    }
    pub fn add_update_range(&self, start: usize, count: usize) {
        self.data.update_ranges.borrow_mut().push((start, count));
    }
    pub fn clear_update_ranges(&self) {
        self.data.update_ranges.borrow_mut().clear();
    }
    pub fn get_component(&self, i: usize, component: usize) -> f64 {
        let a = self.array();
        let v = a.get(i * self.data.stride + self.offset + component);
        match a.scale() {
            Some(scale) if self.normalized => js::max(v / scale, -1.),
            _ => v,
        }
    }
    pub fn set_component(&self, i: usize, component: usize, v: f64) -> &Self {
        let mut a = self.array_mut();
        let v = match a.scale() {
            Some(scale) if self.normalized => js::round(v * scale),
            _ => v,
        };
        a.set(i * self.data.stride + self.offset + component, v);
        drop(a);
        self
    }
    pub fn get_x(&self, i: usize) -> f64 {
        self.get_component(i, 0)
    }
    pub fn get_y(&self, i: usize) -> f64 {
        self.get_component(i, 1)
    }
    pub fn get_z(&self, i: usize) -> f64 {
        self.get_component(i, 2)
    }
    pub fn get_w(&self, i: usize) -> f64 {
        self.get_component(i, 3)
    }
    pub fn get_xyz(&self, i: usize) -> Vector3 {
        Vector3::new(self.get_x(i), self.get_y(i), self.get_z(i))
    }
    pub fn set_x(&self, i: usize, v: f64) -> &Self {
        self.set_component(i, 0, v)
    }
    pub fn set_y(&self, i: usize, v: f64) -> &Self {
        self.set_component(i, 1, v)
    }
    pub fn set_z(&self, i: usize, v: f64) -> &Self {
        self.set_component(i, 2, v)
    }
    pub fn set_w(&self, i: usize, v: f64) -> &Self {
        self.set_component(i, 3, v)
    }
    pub fn set_xy(&self, i: usize, x: f64, y: f64) -> &Self {
        self.set_x(i, x).set_y(i, y)
    }
    pub fn set_xyz(&self, i: usize, x: f64, y: f64, z: f64) -> &Self {
        self.set_x(i, x).set_y(i, y).set_z(i, z)
    }
    pub fn set_xyzw(&self, i: usize, x: f64, y: f64, z: f64, w: f64) -> &Self {
        self.set_xyz(i, x, y, z).set_w(i, w)
    }
    fn map3(&self, call: impl Fn(&mut Vector3)) -> &Self {
        for i in 0..self.count() {
            let mut v = self.get_xyz(i);
            call(&mut v);
            self.set_xyz(i, v.x, v.y, v.z);
        }
        self
    }
    pub fn apply_matrix4(&self, m: Matrix4) -> &Self {
        self.map3(|v| drop(v.apply_matrix4(m)))
    }
    pub fn apply_normal_matrix(&self, m: Matrix3) -> &Self {
        self.map3(|v| drop(v.apply_normal_matrix(m)))
    }
    pub fn transform_direction(&self, m: Matrix4) -> &Self {
        self.map3(|v| drop(v.transform_direction(m)))
    }
}
