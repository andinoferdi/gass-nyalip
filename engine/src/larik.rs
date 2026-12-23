//! Lists of points and numbers, handled alike whether their length is known beforehand or not.

/// Turns every element into something else, keeping the shape: an array stays an array of the same length.
pub trait Peta<T> {
    type Out<U>;
    fn peta<U>(&self, f: impl FnMut(T, usize) -> U) -> Self::Out<U>;
}
impl<T: Clone, const N: usize> Peta<T> for [T; N] {
    type Out<U> = [U; N];
    #[inline]
    fn peta<U>(&self, mut f: impl FnMut(T, usize) -> U) -> [U; N] {
        std::array::from_fn(|i| f(self[i].clone(), i))
    }
}
impl<T: Clone> Peta<T> for [T] {
    type Out<U> = Vec<U>;
    #[inline]
    fn peta<U>(&self, mut f: impl FnMut(T, usize) -> U) -> Vec<U> {
        self.iter().enumerate().map(|(i, v)| f(v.clone(), i)).collect()
    }
}
impl<T: Clone> Peta<T> for Vec<T> {
    type Out<U> = Vec<U>;
    #[inline]
    fn peta<U>(&self, f: impl FnMut(T, usize) -> U) -> Vec<U> {
        self.as_slice().peta(f)
    }
}
pub trait Daftar<T: Clone> {
    fn irisan(&self) -> &[T];
    /// Every element in turn, by value.
    fn tiap(&self) -> std::iter::Cloned<std::slice::Iter<'_, T>> {
        self.irisan().iter().cloned()
    }
    /// Folds from the first to the last.
    fn lipat<S>(&self, first: S, mut f: impl FnMut(S, T, usize) -> S) -> S {
        self.irisan().iter().enumerate().fold(first, |s, (i, v)| f(s, v.clone(), i))
    }
    fn saring(&self, mut f: impl FnMut(T, usize) -> bool) -> Vec<T> {
        self.irisan().iter().enumerate().filter(|(i, v)| f((*v).clone(), *i)).map(|(_, v)| v.clone()).collect()
    }
    /// One list out of the lists each element gives.
    fn datar<U, I: IntoIterator<Item = U>>(&self, mut f: impl FnMut(T, usize) -> I) -> Vec<U> {
        self.irisan().iter().enumerate().flat_map(|(i, v)| f(v.clone(), i)).collect()
    }
    fn ada(&self, mut f: impl FnMut(T, usize) -> bool) -> bool {
        self.irisan().iter().enumerate().any(|(i, v)| f(v.clone(), i))
    }
    fn semua(&self, mut f: impl FnMut(T, usize) -> bool) -> bool {
        self.irisan().iter().enumerate().all(|(i, v)| f(v.clone(), i))
    }
    /// A copy, last element first.
    fn balik(&self) -> Vec<T> {
        self.irisan().iter().rev().cloned().collect()
    }
}
impl<T: Clone> Daftar<T> for [T] {
    fn irisan(&self) -> &[T] {
        self
    }
}

/// Order of two numbers whose difference is given.
pub fn urut(d: f64) -> std::cmp::Ordering {
    d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
}
/// A list in order: `f` gives a number below zero when the first comes first.
pub fn urutkan<T>(mut v: Vec<T>, f: impl Fn(&T, &T) -> f64) -> Vec<T> {
    v.sort_by(|a, b| urut(f(a, b)));
    v
}

/// A list out of single elements and, behind an `@`, whole lists: `larik![@a, (p), @b]`.
#[macro_export]
macro_rules! larik {
    (#$v:ident;) => {};
    (#$v:ident; @$e:expr $(, $($r:tt)*)?) => {
        $v.extend($e.iter().cloned());
        $($crate::larik!(#$v; $($r)*);)?
    };
    (#$v:ident; ($e:expr) $(, $($r:tt)*)?) => {
        $v.push($e);
        $($crate::larik!(#$v; $($r)*);)?
    };
    ($($t:tt)*) => {{
        let mut v = Vec::new();
        $crate::larik!(#v; $($t)*);
        v
    }};
}
