//! Packs what a worker has made into plain bytes, and unpacks it on the other side. The big stores travel beside it untouched.
pub trait Bungkus: Sized {
    fn tulis(&self, o: &mut Vec<u8>);
    fn baca(o: &mut &[u8]) -> Self;
}
pub fn bungkus<T: Bungkus>(v: &T) -> Vec<u8> {
    let mut o = vec![];
    v.tulis(&mut o);
    o
}
pub fn buka<T: Bungkus>(mut b: &[u8]) -> T {
    T::baca(&mut b)
}
macro_rules! angka {
    ($($t:ty as $w:ty),*) => {$(
        impl Bungkus for $t {
            fn tulis(&self, o: &mut Vec<u8>) {
                o.extend_from_slice(&(*self as $w).to_le_bytes());
            }
            fn baca(o: &mut &[u8]) -> Self {
                let (a, b) = o.split_at(size_of::<$w>());
                *o = b;
                <$w>::from_le_bytes(a.try_into().unwrap()) as $t
            }
        }
    )*};
}
angka!(u8 as u8, u16 as u16, u32 as u32, i32 as i32, usize as u32, f32 as f32, f64 as f64);
impl Bungkus for bool {
    fn tulis(&self, o: &mut Vec<u8>) {
        o.push(*self as u8);
    }
    fn baca(o: &mut &[u8]) -> Self {
        u8::baca(o) != 0
    }
}
impl Bungkus for String {
    fn tulis(&self, o: &mut Vec<u8>) {
        self.len().tulis(o);
        o.extend_from_slice(self.as_bytes());
    }
    fn baca(o: &mut &[u8]) -> Self {
        let n = usize::baca(o);
        let (a, b) = o.split_at(n);
        *o = b;
        String::from_utf8_lossy(a).into_owned()
    }
}
impl<T: Bungkus> Bungkus for Vec<T> {
    fn tulis(&self, o: &mut Vec<u8>) {
        self.len().tulis(o);
        self.iter().for_each(|v| v.tulis(o));
    }
    fn baca(o: &mut &[u8]) -> Self {
        (0..usize::baca(o)).map(|_| T::baca(o)).collect()
    }
}
impl<T: Bungkus, const N: usize> Bungkus for [T; N] {
    fn tulis(&self, o: &mut Vec<u8>) {
        self.iter().for_each(|v| v.tulis(o));
    }
    fn baca(o: &mut &[u8]) -> Self {
        std::array::from_fn(|_| T::baca(o))
    }
}
impl<T: Bungkus> Bungkus for Option<T> {
    fn tulis(&self, o: &mut Vec<u8>) {
        self.is_some().tulis(o);
        if let Some(v) = self {
            v.tulis(o);
        }
    }
    fn baca(o: &mut &[u8]) -> Self {
        bool::baca(o).then(|| T::baca(o))
    }
}
impl<A: Bungkus, B: Bungkus> Bungkus for (A, B) {
    fn tulis(&self, o: &mut Vec<u8>) {
        self.0.tulis(o);
        self.1.tulis(o);
    }
    fn baca(o: &mut &[u8]) -> Self {
        let a = A::baca(o);
        (a, B::baca(o))
    }
}
/// Every field, one after the other in the order named here.
#[macro_export]
macro_rules! bungkus {
    ($($t:ident { $($f:ident),* $(,)? })*) => {$(
        impl $crate::bungkus::Bungkus for $t {
            fn tulis(&self, o: &mut Vec<u8>) {
                $($crate::bungkus::Bungkus::tulis(&self.$f, o);)*
            }
            fn baca(o: &mut &[u8]) -> Self {
                $(let $f = $crate::bungkus::Bungkus::baca(o);)*
                $t { $($f),* }
            }
        }
    )*};
}
