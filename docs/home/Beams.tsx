import { useEffect, useRef } from "react";

const SHADER = `
precision highp float;
uniform vec2 size;
uniform float time;
uniform vec3 hand; // where the pointer is, and how much it counts
float hash(vec2 p) { p = fract(p * vec2(123.34, 345.45)); p += dot(p, p + 34.345); return fract(p.x * p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
void main() {
  vec2 p = gl_FragCoord.xy / max(size.y, size.x * 0.45);
  // Across and along the light, which leans like the leg of the R in the logo.
  float across = p.x + 0.6 * p.y + 0.16 * noise(vec2(p.y * 1.3 + time * 0.05, p.x * 0.8));
  float along = p.y * 0.55 - p.x * 0.2;
  float light = 0.52 * noise(vec2(across * 3.0 - time * 0.07, along + time * 0.06));
  light += 0.27 * noise(vec2(across * 11.0 + time * 0.05, along * 1.6 - time * 0.11));
  light += 0.14 * noise(vec2(across * 42.0, along * 2.2 + time * 0.16));
  light += 0.07 * noise(vec2(across * 140.0, along * 3.0));
  vec2 near = p - hand.xy / max(size.y, size.x * 0.45);
  light += hand.z * 0.26 * exp(-dot(near, near) * 16.0);
  light = smoothstep(0.3, 0.82, light);
  vec3 color = mix(vec3(0.03, 0.05, 0.12), vec3(0.10, 0.25, 0.80), smoothstep(0.05, 0.6, light));
  color = mix(color, vec3(0.50, 0.65, 1.0), smoothstep(0.55, 1.0, light));
  color += (hash(gl_FragCoord.xy + fract(time)) - 0.5) * 0.13 * (0.25 + light);
  gl_FragColor = vec4(color, 1);
}`;

/** Light that drifts across the background, and gathers at the pointer. Without WebGL the CSS behind it is what shows. */
export default function Beams() {
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const el = canvas.current!;
    // Drawing this without a graphics card would take all of the processor.
    const gl = el.getContext("webgl", { antialias: false, failIfMajorPerformanceCaveat: true });
    if (!gl) return;
    const program = gl.createProgram();
    for (const [type, source] of [
      [gl.VERTEX_SHADER, "attribute vec2 at; void main() { gl_Position = vec4(at, 0, 1); }"],
      [gl.FRAGMENT_SHADER, SHADER],
    ] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return;
    gl.useProgram(program);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    // One triangle that covers everything.
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.bindAttribLocation(program, 0, "at");
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const size = gl.getUniformLocation(program, "size");
    const time = gl.getUniformLocation(program, "time");
    const hand = gl.getUniformLocation(program, "hand");

    const still = matchMedia("(prefers-reduced-motion: reduce)");
    let frame = 0;
    let seen = false;
    const aim = [0, 0, 0];
    const at = [0, 0, 0];
    function draw(now: number) {
      frame = 0;
      // Streaks this soft need no more points than this, whatever the screen has.
      const scale = Math.min(1, 1400 / el.clientWidth);
      const [w, h] = [Math.round(el.clientWidth * scale), Math.round(el.clientHeight * scale)];
      if (el.width !== w || el.height !== h) [el.width, el.height] = [w, h];
      gl!.viewport(0, 0, w, h);
      gl!.uniform2f(size, w, h);
      gl!.uniform1f(time, still.matches ? 8 : now / 1000);
      // Follows softly. The pointer counts from the top, and the light from the bottom.
      aim.forEach((to, i) => (at[i] += (to - at[i]) * 0.07));
      gl!.uniform3f(hand, at[0] * scale, h - at[1] * scale, still.matches ? 0 : at[2]);
      gl!.drawArrays(gl!.TRIANGLES, 0, 3);
      if (seen && !still.matches) frame = requestAnimationFrame(draw);
    }
    const again = () => void (seen && (frame ||= requestAnimationFrame(draw)));
    // Off the screen it does nothing.
    const watch = new IntersectionObserver(([entry]) => {
      seen = entry.isIntersecting;
      again();
    });
    watch.observe(el);
    addEventListener("resize", again);
    const box = el.parentElement!;
    const move = (e: PointerEvent) => {
      const { left, top } = el.getBoundingClientRect();
      [aim[0], aim[1], aim[2]] = [e.clientX - left, e.clientY - top, 1];
      // It lights up where the pointer came in, instead of flying there.
      if (at[2] < 0.02) [at[0], at[1]] = aim;
    };
    const leave = () => void (aim[2] = 0);
    box.addEventListener("pointermove", move);
    box.addEventListener("pointerleave", leave);
    still.addEventListener("change", again);
    return () => {
      cancelAnimationFrame(frame);
      watch.disconnect();
      removeEventListener("resize", again);
      box.removeEventListener("pointermove", move);
      box.removeEventListener("pointerleave", leave);
      still.removeEventListener("change", again);
    };
  }, []);

  return <canvas className="beams" ref={canvas} aria-hidden="true" />;
}
