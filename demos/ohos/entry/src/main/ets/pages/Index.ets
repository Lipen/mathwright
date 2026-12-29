import image from '@ohos.multimedia.image';
import common from '@ohos.app.ability.common';
import { MathwrightEngine, parseMathwrightError } from 'mathwright-ohos';

interface RasterPreview {
  pixels: image.PixelMap;
  width: number;
  height: number;
  descent: number;
  speechText: string;
}

const FONT_FILE = 'fonts/latinmodern-math.otf';

@Entry
@Component
struct Index {
  private engine: MathwrightEngine | undefined = undefined;
  @State statusText: string = 'Loading font...';
  @State displayPreview: RasterPreview | undefined = undefined;
  @State inlinePreview: RasterPreview | undefined = undefined;

  async aboutToAppear(): Promise<void> {
    try {
      const context = getContext(this) as common.UIAbilityContext;
      const engine = new MathwrightEngine({ cacheEntries: 256 });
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
      this.statusText = 'Rendered by Mathwright N-API';
    } catch (error) {
      const parsed = parseMathwrightError(error as Error);
      this.statusText = `MathwrightError ${parsed.code}: ${parsed.message}`;
    }
  }

  async renderPreview(
    engine: MathwrightEngine,
    tex: string,
    display: boolean,
    fontSize: number,
  ): Promise<RasterPreview> {
    const pxPerEm = vp2px(fontSize);
    const info = engine.layout(tex, { display: display });
    const speechText = engine.speech(tex, { display: display }).text;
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
      descent: info.descent * pxPerEm,
      speechText: speechText,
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
          .accessibilityText(this.displayPreview.speechText)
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
        .accessibilityText(
          'Inline formula: ' + this.inlinePreview.speechText + ' is rendered as an ImageSpan.',
        )
      }
    }
    .padding(24)
    .width('100%')
    .height('100%')
  }
}
