import { useMemo } from "react";
import { BackgroundCanvas, type BackgroundCanvasProps } from "./background-canvas";

type AsciiProps = Pick<BackgroundCanvasProps, "className" | "fade"> & {
  color: string;
  colors: readonly string[];
  contrast: number;
  intensity: number;
  size: number;
  variant: "rings";
  staticFrame?: boolean;
};

const atlas = { chars: " .:;+*x%#@" };
const stillTime = 6;

const rings = /* glsl */ `
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform vec3 uInk;
uniform float uSize;
uniform float uContrast;
uniform float uIntensity;

float glyph(float index, vec2 uv) {
  return texture(uAtlas, vec2((index + uv.x) / uAtlasCount, uv.y)).a;
}

vec4 scene(vec2 frag) {
  float height = max(1.0, round(uSize * uPixelRatio));
  vec2 cell = vec2(max(1.0, round(height * 0.67)), height);
  vec2 grid = frag / cell;
  vec2 sampleAt = (floor(grid) + 0.5) * cell;
  vec2 point = fitted(sampleAt) / 1.1;
  vec2 origin = vec2(0.035 * sin(uTime * 0.25), -0.04);
  float radius = length(point - origin);
  float warp = 1.25 * snoise(point * 2.8 + vec2(0.0, uTime * 0.09));
  float wave = 0.5 + 0.5 * cos(radius * 44.0 + warp - uTime * 1.1);
  float textureWeight = 0.76 + 0.24 * snoise(point * 6.0 - uTime * 0.1);
  float strength = wave * textureWeight;
  float pointerDistance = length((sampleAt - uPointer.xy) / uPixelRatio);
  strength += 0.2 * uPointer.z * (1.0 - smoothstep(0.0, 145.0, pointerDistance));
  strength = clamp((strength - 0.5) * uContrast + 0.5, 0.0, 1.0);

  // Leave room for the centered heading, controls, and expanded guide.
  vec2 clearing = centered(sampleAt) / vec2(390.0, 205.0);
  strength *= mix(0.24, 1.0, smoothstep(0.25, 1.5, length(clearing)));

  float index = strength * (uAtlasCount - 1.0);
  vec2 uv = fract(grid);
  // The atlas cells are square, so preserve each glyph's aspect ratio.
  uv.x = (uv.x - 0.5) * cell.x / cell.y + 0.5;
  float ink = mix(
    glyph(floor(index), uv), glyph(ceil(index), uv), smoothstep(0.0, 1.0, fract(index))
  );
  // Color follows the bands so every palette stop can reach the bright crests.
  float palettePhase = radius * 3.7 + 0.34 * snoise(point * 4.0) + uTime * 0.025;
  vec3 color = uColorsCount > 0 ? loopRamp(uColors, uColorsCount, palettePhase) : uInk;
  return paint(color, ink * strength * uIntensity * uIntro);
}
`;

export function Ascii({
  color, colors, contrast, intensity, size, variant, staticFrame, ...rest
}: AsciiProps) {
  const ink = useMemo(() => ({ uInk: color }), [color]);
  const palette = useMemo(() => ({ uColors: colors }), [colors]);
  const uniforms = useMemo(() => ({
    uContrast: contrast, uIntensity: intensity, uSize: size,
  }), [contrast, intensity, size]);

  return <BackgroundCanvas
    {...rest}
    aria-hidden="true"
    data-slot="ascii"
    data-variant={variant}
    atlas={atlas}
    colors={ink}
    palettes={palette}
    scene={rings}
    uniforms={uniforms}
    still={stillTime}
    time={staticFrame ? stillTime : undefined}
    interactive={!staticFrame}
  />;
}
