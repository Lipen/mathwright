import image from '@ohos.multimedia.image';
import common from '@ohos.app.ability.common';
import { MathWrightEngine, parseMathWrightError } from 'mathwright-ohos';

interface RasterPreview {
  pixels: image.PixelMap;
  width: number;
  height: number;
  ascent: number;
  descent: number;
}

const FONT_FILE = 'fonts/latinmodern-math.otf';

@Entry
@Component
struct Index {
  private engine: MathWrightEngine | undefined = undefined;
  @State ready: boolean = false;
  @State statusText: string = 'Loading font...';
  @State displayPreview: RasterPreview | undefined = undefined;
  @State inlinePreview: RasterPreview | undefined = undefined;

  async aboutToAppear(): Promise<void> {
    try {
      const context = getContext(this) as common.UIAbilityContext;
      const engine = new MathWrightEngine({ cacheEntries: 256 });
      const font = await context.resourceManager.getRawFileContent(FONT_FILE);
      const fontId = engine.registerFont('lm-math', font);
      engine.setDefaultMathFont(fontId);
      this.engine = engine;
      this.displayPreview = await this.renderPreview(
        engine,
        '\\frac{a+b}{c} = \\sqrt{x^2 + y^2}',
        true,
        26,
      );
      this.inlinePreview = await this.renderPreview(
        engine,
        'x^2 + 1 = 0',
        false,
        20,
      );
      this.ready = true;
      this.statusText = 'Rendered by Mathwright N-API';
    } catch (error) {
      const parsed = parseMathWrightError(error as Error);
      this.statusText = `MathWrightError ${parsed.code}: ${parsed.message}`;
    }
  }

  async renderPreview(
    engine: MathWrightEngine,
    tex: string,
    display: boolean,
    fontSize: number,
  ): Promise<RasterPreview> {
    const pxPerEm = vp2px(fontSize);
    const info = engine.layout(tex, { display: display });
    const result = engine.renderRgba(tex, { display: display }, pxPerEm);
    // Pass straight RGBA_8888 data to ArkUI PixelMap creation.
    const pixels = await image.createPixelMap(result.data.buffer as ArrayBuffer, {
      size: { width: result.width, height: result.height },
      pixelFormat: image.PixelMapPixelFormat.RGBA_8888,
      alphaType: image.AlphaType.UNPREMUL,
      editable: false,
    });
    return {
      pixels: pixels,
      width: result.width,
      height: result.height,
      ascent: info.ascent * pxPerEm,
      descent: info.descent * pxPerEm,
    };
  }

  build() {
    Column({ space: 16 }) {
      Text('Mathwright on OpenHarmony')
        .fontSize(22)
        .fontWeight(FontWeight.Bold)
      Text(this.statusText)
        .fontSize(13)
        .fontColor('#57606A')
      if (this.displayPreview !== undefined) {
        Image(this.displayPreview.pixels)
          .width(px2vp(this.displayPreview.width))
          .height(px2vp(this.displayPreview.height))
          .objectFit(ImageFit.None)
      }
      if (this.inlinePreview !== undefined) {
        Text() {
          Span('Inline formula: ')
          ImageSpan(this.inlinePreview.pixels)
            .width(px2vp(this.inlinePreview.width))
            .height(px2vp(this.inlinePreview.height))
            .verticalAlign(ImageSpanAlignment.BASELINE)
            // Lift the image so the formula baseline matches the text baseline.
            .baselineOffset(px2vp(this.inlinePreview.descent))
          Span(' is rendered as an ImageSpan.')
        }
        .fontSize(16)
      }
    }
    .padding(24)
    .width('100%')
    .height('100%')
  }
}
