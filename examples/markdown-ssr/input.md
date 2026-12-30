# Math inside Markdown

Euler's identity $e^{i\pi} + 1 = 0$ stays inline with the sentence.
Escaped dollars like \$5 and inline code such as `$x^2$` stay as written.

```tex
\frac{a+b}{c}
```

A display formula can use its own delimiters on one line.

$$a^2 + b^2 = c^2$$

Or it can span several lines.

$$
\int_0^1 x^2\,dx = \frac{1}{3}
$$

The server-rendered formula hydrates without a first WASM or font request, and a later attribute change renders through the browser engine.
