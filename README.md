# RCV (Rust Computer Vision)

[Followed this course](https://github.com/onlyphantom/cvessentials)

## Affine Transformations

- Pronounciation: Ah-fine
- Definition: Linear transformation followed by a translation

$$
T_\text{trans} = A \cdot \vec{v} + \vec{b} = A \cdot \begin{bmatrix}
    x\\
    y
\end{bmatrix}
+ \vec{b}
$$

Also commonly expressed as a single 2x3 matrix:

$$
T_\text{trans} = M \cdot \vec{v} = \begin{bmatrix}
    a_{00} & a_{01} & b_{00} \\
    a_{10} & a_{11} & b_{10}
\end{bmatrix}
\cdot
\begin{bmatrix}
    x \\
    y \\
    1
\end{bmatrix}
$$

[Check it out on Desmos](https://www.desmos.com/calculator/nvjg4vcmee)