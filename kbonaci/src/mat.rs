use std::{
    mem::MaybeUninit,
    ops::{Add, Mul},
};

#[derive(Clone)]
pub struct DiagMatrix<T, const LEN: usize> {
    pub values: [T; LEN],
}
impl<T, const LEN: usize> DiagMatrix<T, LEN> {
    pub fn new(values: [T; LEN]) -> Self {
        Self { values }
    }
}
impl<T: Default + Copy, const LEN: usize> DiagMatrix<T, LEN> {
    pub fn to_mat(&self) -> Matrix<T, LEN, LEN> {
        let mut out = Matrix::new([[T::default(); LEN]; LEN]);
        for i in 0..LEN {
            out.values[i][i] = self.values[i];
        }
        out
    }
}

#[derive(Clone)]
pub struct Matrix<T, const ROW: usize, const COL: usize> {
    pub values: [[T; COL]; ROW],
}

impl<T, const ROW: usize, const COL: usize> Matrix<T, ROW, COL> {
    pub const fn new(values: [[T; COL]; ROW]) -> Self {
        Self { values }
    }
    pub const fn rows(&self) -> usize {
        ROW
    }
    pub const fn cols(&self) -> usize {
        COL
    }
}

fn eigen_decomposition(m: [[f32; 2]; 2]) -> ([[f32; 2]; 2], [f32; 2]) {
    // Polynôme caractéristique : λ² - tr λ + det = 0
    let trace = m[0][0] + m[1][1];
    let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];

    // Valeurs propres : λ = (tr ± √(tr² - 4det)) / 2
    let delta = (trace * trace - 4.0 * det).sqrt();
    let lambda1 = (trace + delta) / 2.0;
    let lambda2 = (trace - delta) / 2.0;

    // Trouver vecteurs propres
    fn eigenvector(m: [[f32; 2]; 2], lambda: f32) -> [f32; 2] {
        // Résoudre (M - λI)v = 0
        let a = m[0][0] - lambda;
        let b = m[0][1];
        let c = m[1][0];
        let d = m[1][1] - lambda;

        // Choisir une équation non triviale
        if b.abs() > 1e-8 {
            [1.0, -a / b]
        } else if c.abs() > 1e-8 {
            [-d / c, 1.0]
        } else {
            [1.0, 0.0] // cas dégénéré
        }
    }

    let v1 = eigenvector(m, lambda1);
    let v2 = eigenvector(m, lambda2);

    // Matrice P (vecteurs propres en colonnes)
    let p = [[v1[0], v2[0]], [v1[1], v2[1]]];

    // Matrice D (diagonale avec valeurs propres)
    let d = [lambda1, lambda2];

    (p, d)
}

impl<T: Default + Copy + Mul<Output = T> + Add<Output = T>, const ROW: usize>
    faer::traits::num_traits::Pow<usize> for Matrix<T, ROW, ROW>
{
    type Output = Self;

    default fn pow(mut self, rhs: usize) -> Self::Output {
        // TODO Fast exp
        let start = self.clone();
        for i in 0..rhs {
            self = &self * &start;
        }
        self
    }
}
impl faer::traits::num_traits::Pow<f32> for Matrix<f32, 2, 2> {
    type Output = Self;
    
    fn pow(mut self, rhs: f32) -> Self::Output {
        let (p, d) = eigen_decomposition(self.values);
        let p = Matrix::new(p);
        let diag = DiagMatrix::new(d);
        let d_pow = diag.pow(rhs).to_mat();
        &(&p * &d_pow) * &p.inverse().unwrap()
    }
}

impl<RHS: Copy, T: Copy + faer::traits::num_traits::Pow<RHS, Output = T>, const LEN: usize>
    faer::traits::num_traits::Pow<RHS> for DiagMatrix<T, LEN>
{
    type Output = Self;

    fn pow(mut self, rhs: RHS) -> Self::Output {
        for i in 0..LEN {
            self.values[i] = self.values[i].pow(rhs);
        }
        self
    }
}

impl Matrix<f32, 2, 2> {
    pub fn determinant(&self) -> f32 {
        self.values[0][0] * self.values[1][1] - self.values[0][1] * self.values[1][0]
    }
    pub fn inverse(&self) -> Option<Self> {
        let det = self.determinant();
        if det == 0. {
            return None;
        }
        Some(
            Matrix::new([
                [self.values[1][1], -self.values[0][1]],
                [-self.values[1][0], self.values[0][0]],
            ]) * (1.0 / det),
        )
    }
}
impl<const ROW: usize, const COL: usize> Mul<f32> for Matrix<f32, ROW, COL> {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        let mut out = self.clone();
        for i in 0..ROW {
            for j in 0..COL {
                out.values[i][j] *= rhs;
            }
        }
        out
    }
}

impl<T: PartialEq, const ROW: usize, const COL: usize> PartialEq for Matrix<T, ROW, COL> {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values
    }
}
use std::fmt::Debug;
impl<T: Debug, const ROW: usize, const COL: usize> Debug for Matrix<T, ROW, COL> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Matrix")
            .field("values", &self.values)
            .finish()
    }
}

impl<T: Default + Copy, const ROW: usize, const COL: usize> Matrix<T, ROW, COL> {
    pub fn default() -> Self {
        Self::new([[T::default(); COL]; ROW])
    }
}
// TODO: not depend on default+copy using uninit
impl<T: Default + Copy + Add<Output = T>, const ROW: usize, const COL: usize> std::ops::Add
    for Matrix<T, ROW, COL>
{
    type Output = Self;

    default fn add(self, rhs: Self) -> Self::Output {
        naive_add(&self, &rhs)
    }
}
impl<T: Default + Copy + Add<Output = T>, const M: usize, const N: usize>
    std::ops::Add<&Matrix<T, M, N>> for &Matrix<T, M, N>
{
    type Output = Matrix<T, M, N>;

    fn add(self, rhs: &Matrix<T, M, N>) -> Self::Output {
        naive_add(self, rhs)
    }
}

impl<T: Default + Copy + Add<Output = T>> std::ops::Add for Matrix<T, 4, 4> {
    fn add(self, rhs: Self) -> Self::Output {
        let mut out = Self::default();
        for i in 0..4 {
            for j in 0..4 {
                out.values[i][j] = self.values[i][j] + rhs.values[i][j];
            }
        }
        out
    }
}
pub fn naive_add<T: Default + Copy + Add<Output = T>, const M: usize, const N: usize>(
    a: &Matrix<T, M, N>,
    b: &Matrix<T, M, N>,
) -> Matrix<T, M, N> {
    let mut out = Matrix::<T, M, N>::default();
    for i in 0..M {
        for j in 0..N {
            out.values[i][j] = a.values[i][j] + b.values[i][j];
        }
    }
    out
}

pub fn naive_mul<
    T: Default + Copy + Mul<Output = T> + Add<Output = T>,
    const M: usize,
    const N: usize,
    const P: usize,
>(
    a: &Matrix<T, M, N>,
    b: &Matrix<T, N, P>,
) -> Matrix<T, M, P> {
    let mut out = Matrix::<T, M, P>::default();
    for i in 0..out.rows() {
        for j in 0..out.cols() {
            for k in 0..N {
                out.values[i][j] = out.values[i][j] + a.values[i][k] * b.values[k][j];
            }
        }
    }
    out
}

impl<
    T: Default + Copy + Mul<Output = T> + Add<Output = T>,
    const M: usize,
    const N: usize,
    const P: usize,
> std::ops::Mul<&Matrix<T, N, P>> for &Matrix<T, M, N>
{
    type Output = Matrix<T, M, P>;

    fn mul(self, rhs: &Matrix<T, N, P>) -> Self::Output {
        naive_mul(self, rhs)
    }
}
pub struct DMatrix<T> {
    pub values: Vec<Vec<T>>,
}

impl<T> DMatrix<T> {
    pub const fn new(values: Vec<Vec<T>>) -> Self {
        Self { values }
    }
    pub const fn rows(&self) -> usize {
        self.values.len()
    }
    pub fn cols(&self) -> usize {
        self.values[0].len()
    }
}
impl<T: Default + Copy> DMatrix<T> {
    pub fn default(rows: usize, cols: usize) -> Self {
        Self::new(vec![vec![T::default(); cols]; rows])
    }
}
// TODO: not depend on default+copy using uninit
impl<T: Default + Copy + Add<Output = T>> std::ops::Add for DMatrix<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        assert_eq!(self.rows(), rhs.rows());
        assert_eq!(self.cols(), rhs.cols());
        let mut out = Self::default(self.rows(), self.cols());
        for i in 0..self.rows() {
            for j in 0..self.cols() {
                out.values[i][j] = self.values[i][j] + rhs.values[i][j];
            }
        }
        out
    }
}

impl<T: Default + Copy + Add<Output = T>> std::ops::Add<&DMatrix<T>> for &DMatrix<T> {
    type Output = DMatrix<T>;

    fn add(self, rhs: &DMatrix<T>) -> Self::Output {
        assert_eq!(self.rows(), rhs.rows());
        assert_eq!(self.cols(), rhs.cols());
        let mut out = DMatrix::<T>::default(self.rows(), self.cols());
        for i in 0..self.rows() {
            for j in 0..self.cols() {
                out.values[i][j] = self.values[i][j] + rhs.values[i][j];
            }
        }
        out
    }
}
