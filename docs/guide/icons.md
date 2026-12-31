# svg icons

Write shapes right in your `.tsx`, or import an `.svg` file.

```tsx
import logo from "./logo.svg";

<svg className="icon" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
  <path d="M3 6h18M3 12h18M3 18h18" />
</svg>

<img src={logo} alt="Shop logo" width={48} />
```

- Shapes: `path circle ellipse rect line polyline polygon`, grouped with `g`
- Fill and stroke: `fill`, `stroke`, `stroke-width`, `stroke-linecap`, `stroke-linejoin`, `stroke-miterlimit`, `stroke-dasharray`, `stroke-dashoffset`, `fill-rule`, `fill-opacity`, `stroke-opacity`, `opacity`
- `transform` in svg: `translate scale rotate matrix skewX skewY`
- In `.tsx` you can write either `strokeWidth` or `stroke-width`.
- Icons are sharp at every screen scale and do not count toward the image memory limit, because they are drawn directly from their shapes.
- An icon that you use in many places is in the program only once.

**Changing the color:** set `fill` or `stroke` to `currentColor`, then set `color` on the `<svg>` in CSS. This works with `:hover` and `transition`. As in browsers, you cannot change the colors inside an `<img>`.

**Shapes from your data:** the `d` of a `<path>` can be a value, such as `<path d={line} />`. This is how the [charts](../components/line-chart.md) are drawn. With `preserveAspectRatio="none"`, the picture fills its box, and `vectorEffect="non-scaling-stroke"` keeps the lines as thin as they are.

**Screen readers:** add `aria-label` or `<title>`. Without one, the icon is skipped.

**Not yet** (the compiler reports an error for each)

- `linearGradient`, `url(#...)`, `text`, `image`, `use`, `mask`, `clipPath`, `filter`, `<animate>`
- Shapes that change with state, other than the `d` of a `<path>`. Use separate `<svg>` tags and choose one with a condition. `width` and `height` can change.
- `className` or `onClick` on the shapes inside. Put them on the `<svg>`.
- `opacity` on a group with several shapes, or on a shape with both fill and stroke. Use `opacity` on the `<svg>` in CSS.
- Strokes on shapes that are stretched in one direction, unless they have `vectorEffect="non-scaling-stroke"`, and values of `preserveAspectRatio` other than `none` and the usual one
- `width="100%"`. Set it in CSS.
