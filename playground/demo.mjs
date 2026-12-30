import init, { MathwrightEngine } from "./pkg/mathwright_wasm.js";

const assetBase = new URL(".", import.meta.url);

const sourceInput = document.getElementById("source");
const formatSelect = document.getElementById("format");
const displayInput = document.getElementById("display");
const sizeInput = document.getElementById("size");
const fontSelect = document.getElementById("font");
const stageWrap = document.getElementById("stage-wrap");
const stageTools = document.getElementById("stage-tools");
const stage = document.getElementById("stage");
const stageBadge = document.getElementById("stage-badge");
const metricsBox = document.getElementById("metrics");
const errorBox = document.getElementById("error");
const partialInput = document.getElementById("partial");
const pdfTextInput = document.getElementById("pdf-text");
const tabs = Array.from(document.querySelectorAll("#tabs button"));
const modes = Array.from(document.querySelectorAll("#modes button"));
const samplesDialog = document.getElementById("samples-dialog");
const samplesContent = document.getElementById("samples-content");
const openSamplesButton = document.getElementById("open-samples");
const closeSamplesButton = document.getElementById("samples-close");
const shareLinkButton = document.getElementById("share-link");
const copyTexButton = document.getElementById("copy-tex");
const downloadSvgButton = document.getElementById("download-svg");
const downloadPngButton = document.getElementById("download-png");
const downloadPdfButton = document.getElementById("download-pdf");

const initialParams = new URLSearchParams(window.location.search);
const requestedFormat = initialParams.get("format");
if (requestedFormat && Array.from(formatSelect.options).some((option) => option.value === requestedFormat)) {
  formatSelect.value = requestedFormat;
}
const requestedSource = initialParams.get("source");
if (requestedSource) {
  sourceInput.value = requestedSource;
}
const requestedDisplay = initialParams.get("display");
if (requestedDisplay !== null) {
  displayInput.checked = !["0", "false", "off"].includes(requestedDisplay.toLowerCase());
}
const requestedSize = initialParams.get("size");
if (requestedSize !== null) {
  const parsedSize = Number(requestedSize);
  if (Number.isFinite(parsedSize) && parsedSize >= 8 && parsedSize <= 160) {
    sizeInput.value = String(parsedSize);
  }
}

const TOKEN_RULES = {
  tex: {
    pattern: /(%[^\n]*)|(\\(?:[a-zA-Z@]+|.))|(\d+(?:\.\d+)?)|([{}^_])|([+\-*/=<>|!&,:;])/g,
    classes: ["tok-comment", "tok-command", "tok-number", "tok-brace", "tok-operator"],
  },
  "typst-math": {
    pattern: /(\/\/[^\n]*)|(#[A-Za-z][A-Za-z0-9-]*)|("(?:[^"\\]|\\.)*")|(\d+(?:\.\d+)?)|([()\[\]{}^_])|([+\-*/=<>|!&,:;])/g,
    classes: ["tok-comment", "tok-command", "tok-string", "tok-number", "tok-brace", "tok-operator"],
  },
  unicodemath: {
    pattern: /(%[^\n]*)|(\\(?:[a-zA-Z@]+|.))|(\d+(?:\.\d+)?)|([{}()\[\]^_])|([+\-*/=<>|!&,:;±×÷≤≥≠≈∞∑∏∫√])/g,
    classes: ["tok-comment", "tok-command", "tok-number", "tok-brace", "tok-operator"],
  },
  asciimath: {
    pattern: /("(?:[^"\\]|\\.)*")|(\b(?:sqrt|root|frac|binom|text|color|hat|bar|vec|tilde|dot|ddot|ul|overarc|obrace|ubrace|cancel|abs|norm|floor|ceil|bb|bbb|cc|tt|fr|sf|sum|prod|int|iint|iiint|oint|lim|sin|cos|tan|log|ln|exp|max|min|alpha|beta|gamma|delta|theta|lambda|mu|nu|pi|rho|sigma|phi|psi|omega|in|sub|sup|sube|supe|oo|xx)\b)|(\d+(?:\.\d+)?)|([{}()\[\]^_])|([+\-*/=<>|!&,:;@]+)/g,
    classes: ["tok-string", "tok-command", "tok-number", "tok-brace", "tok-operator"],
  },
  markup: {
    pattern: /(<!--[\s\S]*?-->|<!\[CDATA\[[\s\S]*?\]\]>)|(<\/?[A-Za-z_][\w:.-]*)|(\/?>)|([A-Za-z_][\w:.-]*(?=\s*=))|("[^"]*"|'[^']*')|(\d+(?:\.\d+)?)|([=+\-*/<>|!&,:;])/g,
    classes: ["tok-comment", "tok-tag", "tok-brace", "tok-attr", "tok-string", "tok-number", "tok-operator"],
  },
  "ast-json": {
    pattern: /("(?:\\.|[^"\\])*")(?=\s*:)|("(?:\\.|[^"\\])*")|(-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)|\b(true|false|null)\b|([{}\[\],:])/g,
    classes: ["tok-attr", "tok-string", "tok-number", "tok-constant", "tok-brace"],
  },
};
TOKEN_RULES.mathml = TOKEN_RULES.markup;
TOKEN_RULES.omml = TOKEN_RULES.markup;

function resolveHighlightFormat(format, text) {
  if (format && format !== "auto") {
    return format;
  }
  const trimmed = text.trimStart();
  if (trimmed.startsWith("<")) {
    return /<m:oMath\b|<m:oMathPara\b/i.test(trimmed) ? "omml" : "mathml";
  }
  if (trimmed.startsWith("{") || trimmed.startsWith("[")) {
    return "ast-json";
  }
  if (trimmed.includes("//") || /^#/m.test(trimmed)) {
    return "typst-math";
  }
  return "tex";
}

function appendHighlighted(container, text, format) {
  const rule = TOKEN_RULES[resolveHighlightFormat(format, text)];
  if (!rule) {
    container.textContent = text;
    return;
  }
  const fragment = document.createDocumentFragment();
  const append = (chunk, className) => {
    if (!chunk) return;
    if (!className) {
      fragment.append(document.createTextNode(chunk));
      return;
    }
    const span = document.createElement("span");
    span.className = className;
    span.textContent = chunk;
    fragment.append(span);
  };
  rule.pattern.lastIndex = 0;
  let cursor = 0;
  let match;
  while ((match = rule.pattern.exec(text))) {
    append(text.slice(cursor, match.index));
    let className;
    for (let group = 1; group <= rule.classes.length; group += 1) {
      if (match[group] !== undefined) {
        className = rule.classes[group - 1];
        break;
      }
    }
    append(match[0], className);
    cursor = rule.pattern.lastIndex;
  }
  append(text.slice(cursor));
  if (text.endsWith("\n")) append(" ");
  container.replaceChildren(fragment);
}

function appendSampleCode(container, sample) {
  const source = sample.input.replace(/\s+/g, " ").trim();
  container.className = `sample-code sample-code--${sample.format}`;
  appendHighlighted(container, source, sample.format);
}

const isRu = document.documentElement.lang === "ru";

const RU_TEXT = {
  "Format": "Формат",
  "Font": "Шрифт",
  "Size": "Размер",
  "Display": "Отдельной строкой",
  "Use display math style": "Показывать формулу отдельной строкой",
  "Preview": "Просмотр",
  "Partial": "Частичный",
  "PDF text": "Текст PDF",
  "Render unfinished TeX and Typst math while typing": "Частичный рендер незавершённых формул TeX и Typst math",
  "Partial is available only for TeX and Typst math": "Частичный рендер доступен только для TeX и Typst math",
  "Render settings": "Настройки рендера",
  "Source": "Исходник",
  "Examples": "Примеры",
  "Inspect": "Инспекция",
  "Copy TeX": "Копировать TeX",
  "Share link": "Поделиться ссылкой",
  "Link copied": "Ссылка скопирована",
  "Link is too long": "Ссылка слишком длинная",
  "Copy link failed": "Не удалось скопировать ссылку",
  "Copy failed": "Не удалось скопировать",
  "Download SVG": "Скачать SVG",
  "Download PNG": "Скачать PNG",
  "Download PDF": "Скачать PDF",
  "Invalid input": "Некорректный ввод",
  "Text output": "Текстовый вывод",
  "Select all": "Выделить всё",
  "Copy all": "Копировать всё",
  "Copy selection": "Копировать выделенное",
  "Copied": "Скопировано",
  "Press Ctrl+C": "Нажмите Ctrl+C",
  "Background": "Фон",
  "PNG background": "Фон PNG",
  "Opaque dark backgrounds switch the default ink to white": "На тёмном непрозрачном фоне цвет формулы по умолчанию становится белым",
  "Transparent": "Прозрачный",
  "White": "Белый",
  "Dark": "Тёмный",
  "Custom": "Свой",
  "Custom PNG background color": "Свой цвет фона PNG",
  "Rasterized formula": "Растровая формула",
  "No font metrics available for this input": "Для этого ввода нет метрик шрифта",
  "Fonts": "Шрифты",
  "font": "шрифт",
  "fingerprint": "отпечаток",
  "glyphs": "глифы",
  "code points": "кодовые точки",
  "variants": "варианты",
  "assemblies": "сборки",
  "covered / requested": "покрыто / запрошено",
  "Canvas preview. Drag to pan, use the zoom controls or plus and minus keys to zoom, and press 0 to reset.": "Просмотр Canvas. Перетаскивайте для панорамирования, масштабируйте кнопками или клавишами плюс и минус, сброс по клавише 0.",
  "Canvas zoom": "Масштаб Canvas",
  "Zoom out": "Уменьшить",
  "Zoom in": "Увеличить",
  "Fit formula and reset view": "Вписать формулу и сбросить вид",
  "Reset": "Сбросить",
  "Ink": "Цвет чернил",
  "Canvas ink color": "Цвет чернил Canvas",
  "Theme": "Тема",
  "Black": "Чёрный",
  "Custom canvas ink color": "Свой цвет чернил Canvas",
  "Choose color": "Выберите цвет",
  "Hex color": "HEX-цвет",
  "No capabilities available": "Возможности недоступны",
  "No validation report": "Нет отчёта проверки",
  "No exports available for an invalid input": "Для некорректного ввода нет экспорта",
  "Computing exports and hashes…": "Считаем экспорт и хеши…",
  "No exports available": "Экспорт недоступен",
  "Parse did not produce IR for this input": "Разбор не дал IR для этого ввода",
  "Inspect did not produce a model for this input": "Инспекция не дала модель для этого ввода",
  "Measure did not produce metrics for this input": "Измерение не дало метрик для этого ввода",
  "Rendering PNG…": "Отрисовываем PNG…",
  "Error": "Ошибка",
  "Input": "Ввод",
  "code": "код",
  "offset": "смещение",
  "last valid result": "последний корректный результат",
  "input error": "ошибка ввода",
  "format": "формат",
  "width": "ширина",
  "ascent": "подъём",
  "descent": "спуск",
  "draw commands": "команд отрисовки",
  "losses": "потерь",
  "diagnostics": "диагностик",
  "warnings": "предупреждений",
  "error · showing last valid result": "ошибка · показан последний корректный результат",
  "error · no valid result yet": "ошибка · корректного результата ещё нет",
  "Fraction and radical": "Дробь и корень",
  "Sum of squares": "Сумма квадратов",
  "Matrix": "Матрица",
  "Limit": "Предел",
  "Integral": "Интеграл",
  "Font styles and accents": "Стили шрифта и акценты",
  "Piecewise function": "Кусочная функция",
  "Binomial coefficient": "Биномиальный коэффициент",
  "Aligned equations": "Выровненные уравнения",
  "Colored identity": "Цветное тождество",
  "Stretchy delimiters": "Растяжимые скобки",
  "Frames, fractions and middle bars": "Рамки, дроби и средние черты",
  "Underbrace annotation": "Подпись под фигурной скобкой",
  "Text and operator names": "Текст и имена операторов",
  "Extension relations": "Расширенные отношения",
  "Fraction and root": "Дробь и корень",
  "Fraction": "Дробь",
  "Square root": "Квадратный корень",
  "Cube root": "Кубический корень",
  "Radical with power": "Корень со степенью",
  "Quadratic formula": "Формула квадратного уравнения",
  "Row plus number": "Строка и число",
  "Presentation color": "Цвет в представлении",
  "Parse": "Разбор",
  "Measure": "Измерение",
  "Validate": "Проверка",
  "Capabilities": "Возможности",
  "Exports": "Экспорт",
  "Partial preview": "Частичный предпросмотр",
  "incomplete": "незавершённых",
  "Partial preview shows SVG only": "Частичный предпросмотр доступен только как SVG",
  "partial preview": "частичный предпросмотр",
};

const tr = (value) => (isRu ? (RU_TEXT[value] ?? value) : value);

function syncPartialAvailability() {
  if (!partialInput) return;
  const supported = formatSelect.value === "tex" || formatSelect.value === "typst-math";
  if (!supported && partialInput.checked) {
    partialInput.checked = false;
  }
  partialInput.disabled = !supported;
  const control = partialInput.closest(".check-partial");
  if (control) {
    control.title = supported
      ? tr("Render unfinished TeX and Typst math while typing")
      : tr("Partial is available only for TeX and Typst math");
  }
}

function localizeStaticUi() {
  if (!isRu) return;
  const setLabelText = (control, text) => {
    const label = document.querySelector(control)?.closest("label");
    const span = label?.querySelector(":scope > span");
    if (span) span.textContent = text;
  };
  const setButtonText = (buttonId, text) => {
    const button = document.getElementById(buttonId);
    if (!button) return;
    for (const node of Array.from(button.childNodes).reverse()) {
      if (node.nodeType === Node.TEXT_NODE && node.textContent.trim()) {
        node.textContent = ` ${text}`;
        return;
      }
    }
  };

  setLabelText("#format", tr("Format"));
  setLabelText("#font", tr("Font"));
  const sizeLabel = document.querySelector(".control-size > span");
  if (sizeLabel) sizeLabel.textContent = tr("Size");
  const displayLabel = document.querySelector(".check-display .check-label");
  if (displayLabel) displayLabel.textContent = tr("Display");
  const displayControl = document.querySelector(".check-display");
  if (displayControl) displayControl.title = tr("Use display math style");
  const formatOptions = {
    tex: "TeX",
    unicodemath: "UnicodeMath",
    asciimath: "AsciiMath",
    mathml: "MathML Core",
    omml: "OMML (Office Math)",
    "ast-json": "AST JSON",
    auto: "Автоопределение",
  };
  for (const option of formatSelect.options) {
    if (formatOptions[option.value]) option.textContent = formatOptions[option.value];
  }
  const partialLabel = document.querySelector(".check-partial .check-label");
  if (partialLabel) partialLabel.textContent = tr("Partial");
  const pdfTextLabel = document.querySelector(".check-pdf-text .check-label");
  if (pdfTextLabel) pdfTextLabel.textContent = tr("PDF text");
  const pdfTextControl = pdfTextInput?.closest(".check-pdf-text");
  if (pdfTextControl) {
    pdfTextControl.title =
      isRu
        ? "Добавить выделяемый текстовый слой PDF с Type3 и ToUnicode"
        : "Include a selectable PDF text layer with Type3 glyphs and ToUnicode";
  }
  const inputHeading = document.getElementById("input-heading");
  if (inputHeading) inputHeading.textContent = tr("Source");
  setButtonText("open-samples", tr("Examples"));
  setButtonText("share-link", tr("Share link"));
  setButtonText("copy-tex", tr("Copy TeX"));
  setButtonText("download-svg", tr("Download SVG"));
  setButtonText("download-png", tr("Download PNG"));
  setButtonText("download-pdf", tr("Download PDF"));
  const modesLabels = { render: tr("Preview"), data: tr("Inspect") };
  for (const button of modes) button.textContent = modesLabels[button.dataset.mode] || button.textContent;
  const dataTabs = {
    parse: tr("Parse"),
    inspect: tr("Inspect"),
    measure: tr("Measure"),
    validate: tr("Validate"),
    capabilities: tr("Capabilities"),
    fonts: tr("Fonts"),
    exports: tr("Exports"),
  };
  for (const button of tabs) {
    const tab = button.dataset.tab;
    if (dataTabs[tab]) button.textContent = dataTabs[tab];
  }
  const samplesTitle = document.getElementById("samples-title");
  if (samplesTitle) samplesTitle.textContent = tr("Examples");
  if (closeSamplesButton) {
    closeSamplesButton.setAttribute("aria-label", "Закрыть примеры");
    closeSamplesButton.title = "Закрыть";
  }
  const outputSettings = document.getElementById("output-settings");
  if (outputSettings) outputSettings.setAttribute("aria-label", tr("Render settings"));
  const outputPanel = document.querySelector(".output-panel");
  if (outputPanel) outputPanel.setAttribute("aria-label", "Вывод");
  const modesGroup = document.getElementById("modes");
  if (modesGroup) modesGroup.setAttribute("aria-label", "Режим Playground");
  const tabsGroup = document.getElementById("tabs");
  if (tabsGroup) tabsGroup.setAttribute("aria-label", "Вид вывода");
  syncPartialAvailability();
}

localizeStaticUi();
syncPartialAvailability();

const sourceHighlight = document.getElementById("source-highlight");
const sourceEditor = sourceInput.closest(".source-editor");

function syncSourceScroll() {
  if (!sourceHighlight) {
    return;
  }
  sourceHighlight.scrollTop = sourceInput.scrollTop;
  sourceHighlight.scrollLeft = sourceInput.scrollLeft;
}

function updateSourceHighlight() {
  if (!sourceHighlight) {
    return;
  }
  appendHighlighted(sourceHighlight, sourceInput.value, formatSelect.value);
  sourceEditor?.classList.add("is-highlighted");
  syncSourceScroll();
}

updateSourceHighlight();

const ICON_PATHS = {
  play: '<path d="M7 4.5v15l12-7.5-12-7.5Z"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>',
  link: '<path d="M10 13a5 5 0 0 0 7.07 0l2.12-2.12a5 5 0 0 0-7.07-7.07L10.7 5.23"/><path d="M14 11a5 5 0 0 0-7.07 0L4.81 13.12a5 5 0 0 0 7.07 7.07l1.41-1.41"/>',
  check: '<path d="M5 12.5l4.5 4.5L19 6.5"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  minus: '<path d="M5 12h14"/>',
  fit: '<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>',
  selectAll: '<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M8 9h8M8 12h8M8 15h5"/>',
};

function icon(name) {
  return `<svg class="icon" viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICON_PATHS[name] || ""}</svg>`;
}

function astNode(id, kind) {
  return { id, kind };
}

function astIdentifier(id, text) {
  return astNode(id, { type: "identifier", text, variant: "italic", role: "ordinary" });
}

function astNumber(id, text) {
  return astNode(id, { type: "number", text, variant: "normal", role: "ordinary" });
}

function astOperator(id, symbol, role = "binary") {
  return astNode(id, { type: "operator", symbol, variant: "normal", role });
}

function astRow(id, children) {
  return astNode(id, { type: "row", children });
}

function astDocument(expression) {
  return JSON.stringify(
    {
      input_schema: "ast-json/1",
      display: true,
      expression,
      metadata: { display: true },
    },
    null,
    2,
  );
}

const AST_SAMPLE = astDocument(
  astRow(0, [astIdentifier(1, "x"), astOperator(2, "+"), astNumber(3, "1")]),
);

const AST_FRACTION_SAMPLE = astDocument(
  astRow(0, [
    {
      ...astNode(1, {
        type: "fraction",
        numerator: astRow(2, [astIdentifier(3, "a"), astOperator(4, "+"), astIdentifier(5, "b")]),
        denominator: astIdentifier(6, "c"),
      }),
      presentation: { bar: true },
    },
    astOperator(7, "=", "relation"),
    astIdentifier(8, "d"),
  ]),
);

const AST_PRESENTATION_SAMPLE = astDocument({
  ...astRow(0, [astIdentifier(1, "a"), astOperator(2, "+"), astIdentifier(3, "b")]),
  presentation: { color: { r: 37, g: 99, b: 235, a: 255 } },
});

const SAMPLE_GROUPS = [
  { format: "tex", label: "TeX" },
  { format: "typst-math", label: "Typst math" },
  { format: "unicodemath", label: "UnicodeMath" },
  { format: "asciimath", label: "AsciiMath" },
  { format: "mathml", label: "MathML" },
  { format: "omml", label: "OMML" },
  { format: "ast-json", label: "AST JSON" },
];

const SAMPLES = [
  { id: "tex-fraction", format: "tex", label: "Fraction and radical", input: "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}" },
  { id: "tex-sum", format: "tex", label: "Sum of squares", input: "\\sum_{i=1}^{n} i^2 = \\frac{n(n+1)(2n+1)}{6}" },
  { id: "tex-matrix", format: "tex", label: "Matrix", input: "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}" },
  { id: "tex-limit", format: "tex", label: "Limit", input: "\\lim_{x \\to 0} \\frac{\\sin x}{x} = 1" },
  { id: "tex-integral", format: "tex", label: "Integral", input: "\\int_0^\\infty e^{-x^2}\\,dx = \\frac{\\sqrt{\\pi}}{2}" },
  { id: "tex-styles", format: "tex", label: "Font styles and accents", input: "\\mathbb{R}^n \\to \\mathbb{C}, \\quad \\widehat{f} = \\vec{v}" },
  { id: "tex-cases", format: "tex", label: "Piecewise function", input: "f(x) = \\begin{cases} x^2 & x \\ge 0 \\\\ -x & x < 0 \\end{cases}" },
  { id: "tex-binomial", format: "tex", label: "Binomial coefficient", input: "\\binom{n}{k} = \\frac{n!}{k!(n-k)!}" },
  { id: "tex-aligned", format: "tex", label: "Aligned equations", input: "\\begin{aligned} (a+b)^2 &= a^2 + 2ab + b^2 \\\\ (a-b)^2 &= a^2 - 2ab + b^2 \\end{aligned}" },
  { id: "tex-color", format: "tex", label: "Colored identity", input: "\\boxed{\\textcolor{#2563eb}{a^2} + \\textcolor{#dc2626}{b^2} = \\textcolor{#16a34a}{c^2}}" },
  { id: "tex-delimiters", format: "tex", label: "Stretchy delimiters", input: "\\left\\lfloor \\frac{n}{2} \\right\\rfloor + \\left\\lceil \\frac{n}{2} \\right\\rceil = n" },
  { id: "tex-subset", format: "tex", label: "Frames, fractions and middle bars", input: "\\colorbox{#fff3bf}{\\boldsymbol{x}} = \\cfrac[l]{1}{1+\\cfrac{1}{x}} \\quad \\left\\lang a \\middle| b \\right\\rang \\quad \\xcancel{y}" },
  { id: "tex-underbrace", format: "tex", label: "Underbrace annotation", input: "\\underbrace{1+2+\\cdots+n}_{n} = \\frac{n(n+1)}{2}" },
  { id: "tex-text", format: "tex", label: "Text and operator names", input: "\\text{if } x > 0 \\text{ then } \\operatorname{sgn}(x) = 1" },
  { id: "tex-extensions", format: "tex", label: "Extensions: relation, lap and arrow", input: "a \\coloneqq b \\xrightarrow[n\\to\\infty]{} c \\quad \\sum_{i=1}^{n} \\mathclap{i}" },
  { id: "tex-error", format: "tex", label: "Invalid input", input: "\\frac{" },
  { id: "typst-fraction", format: "typst-math", label: "Fraction and root", input: "(a+b)/c = sqrt(x^2 + y^2)" },
  { id: "typst-sum", format: "typst-math", label: "Sum of squares", input: "sum_(i=1)^n i^2 = (n(n+1)(2n+1))/6" },
  { id: "typst-matrix", format: "typst-math", label: "Matrix", input: "mat(a, b; c, d)" },
  { id: "typst-cases", format: "typst-math", label: "Piecewise function", input: "cases(x^2 & \"if\" x >= 0, -x & \"otherwise\")" },
  { id: "typst-accents-cancel", format: "typst-math", label: "Accents, cancel and attach", input: "overbracket(a + b) + cancel(x, cross: #true, stroke: #dc2626) + attach(y, t: 1, b: 2)" },
  { id: "typst-matrix-options", format: "typst-math", label: "Matrix options and color", input: "mat(augment: #1, gap: #0.4em, 1, 2; 3, 4) + #text(fill: #2563eb, x^2)" },
  { id: "typst-relations", format: "typst-math", label: "Extension relations", input: "a ≔ b ∷ c" },
  { id: "unicodemath-root", format: "unicodemath", label: "Square root", input: "√(x² + y²)" },
  { id: "unicodemath-fraction", format: "unicodemath", label: "Fraction", input: "{a+b}/c = d" },
  { id: "unicodemath-matrix", format: "unicodemath", label: "Matrix", input: "■(a&b@c&d)" },
  { id: "unicodemath-sum", format: "unicodemath", label: "Sum of squares", input: "∑_{i=1}^n i² = {n(n+1)(2n+1)}/6" },
  { id: "unicodemath-cuberoot", format: "unicodemath", label: "Cube root", input: "√[3]{x³ + y³}" },
  { id: "unicodemath-relations", format: "unicodemath", label: "Extension relations", input: "a ≔ b ≕ c" },
  { id: "asciimath-fraction", format: "asciimath", label: "Fraction and root", input: "sqrt((a+b)/c + x^2)" },
  { id: "asciimath-sum", format: "asciimath", label: "Sum of squares", input: "sum_(i=1)^n i^2 = (n(n+1)(2n+1))/6" },
  { id: "asciimath-matrix", format: "asciimath", label: "Matrix", input: "[[a,b],[c,d]]" },
  { id: "asciimath-cases", format: "asciimath", label: "Piecewise function", input: "{(x^2, x >= 0),(-x, x < 0):}" },
  { id: "asciimath-relations", format: "asciimath", label: "Extension relations", input: "a coloneqq b dblcolon c" },
  { id: "mathml-fraction", format: "mathml", label: "Fraction", input: "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>" },
  { id: "mathml-root", format: "mathml", label: "Radical with power", input: "<math><msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow></msqrt></math>" },
  { id: "mathml-quadratic", format: "mathml", label: "Quadratic formula", input: "<math><mi>x</mi><mo>=</mo><mfrac><mrow><mo>-</mo><mi>b</mi><mo>±</mo><msqrt><mrow><msup><mi>b</mi><mn>2</mn></msup><mo>-</mo><mn>4</mn><mi>a</mi><mi>c</mi></mrow></msqrt></mrow><mrow><mn>2</mn><mi>a</mi></mrow></mfrac></math>" },
  { id: "omml-fraction", format: "omml", label: "Fraction", input: "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:f><m:num><m:r><m:t>a+b</m:t></m:r></m:num><m:den><m:r><m:t>c</m:t></m:r></m:den></m:f></m:oMath>" },
  { id: "omml-root", format: "omml", label: "Radical with power", input: "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:rad><m:radPr><m:degHide m:val=\"1\"/></m:radPr><m:deg/><m:e><m:sSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup><m:r><m:t>+1</m:t></m:r></m:e></m:rad></m:oMath>" },
  { id: "omml-matrix", format: "omml", label: "Matrix", input: "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:d><m:dPr><m:begChr m:val=\"(\"/><m:endChr m:val=\")\"/></m:dPr><m:e><m:m><m:mr><m:e><m:r><m:t>a</m:t></m:r></m:e><m:e><m:r><m:t>b</m:t></m:r></m:e></m:mr><m:mr><m:e><m:r><m:t>c</m:t></m:r></m:e><m:e><m:r><m:t>d</m:t></m:r></m:e></m:mr></m:m></m:e></m:d></m:oMath>" },
  { id: "omml-sum", format: "omml", label: "Sum of squares", input: "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:nary><m:naryPr><m:chr m:val=\"∑\"/><m:limLoc m:val=\"undOvr\"/></m:naryPr><m:sub><m:r><m:t>i=1</m:t></m:r></m:sub><m:sup><m:r><m:t>n</m:t></m:r></m:sup><m:e><m:sSup><m:e><m:r><m:t>i</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup></m:e></m:nary></m:oMath>" },
  { id: "ast-json", format: "ast-json", label: "Row plus number", input: AST_SAMPLE },
  { id: "ast-json-fraction", format: "ast-json", label: "Fraction", input: AST_FRACTION_SAMPLE },
  { id: "ast-json-presentation", format: "ast-json", label: "Presentation color", input: AST_PRESENTATION_SAMPLE },
];

const DATA_TABS = new Set(["parse", "inspect", "measure", "validate", "capabilities", "fonts", "exports"]);
const DATA_LABELS = {
  parse: "Parse",
  inspect: "Inspect",
  measure: "Measure",
  validate: "Validate",
  capabilities: "Capabilities",
  fonts: "Fonts",
  exports: "Exports",
};

let engine = null;
let fontIds = {};
let activeMode = "render";
let activeTab = "svg";
let last = null;
let renderSequence = 0;
let stageSequence = 0;
let liveTimer = null;
let lastGood = null;
let samplesBuilt = false;
let activeCanvas = null;
let canvasInkMode = "theme";
let canvasCustomInk = "#1b2330";
let canvasInkRaf = 0;
let activeColorPicker = null;
let pngBackgroundMode = "white";
let pngCustomBackground = "#f5f3ff";
let activeCodeCleanup = null;
const previewCache = new Map();

function applyTheme(scheme) {
  document.documentElement.dataset.theme = scheme === "dark" ? "dark" : "light";
  document.documentElement.style.colorScheme = scheme === "dark" ? "dark" : "light";
  refreshThemeCanvas();
}

window.addEventListener("message", (event) => {
  if (event.data && event.data.type === "mw-theme") {
    applyTheme(event.data.scheme);
  }
});

window.addEventListener("mw-theme-change", () => {
  refreshThemeCanvas();
});

const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");
if (typeof darkQuery.addEventListener === "function") {
  darkQuery.addEventListener("change", refreshThemeCanvas);
}

/* Examples dialog */

function buildSamplesDialog() {
  samplesContent.replaceChildren();
  for (const group of SAMPLE_GROUPS) {
    const groupSamples = SAMPLES.filter((sample) => sample.format === group.format);
    if (!groupSamples.length) {
      continue;
    }
    const section = document.createElement("section");
    section.className = "sample-group";
    section.dataset.format = group.format;

    const title = document.createElement("h3");
    title.className = "sample-group-title";
    title.textContent = group.label;

    const grid = document.createElement("div");
    grid.className = "sample-grid";
    for (const sample of groupSamples) {
      const card = document.createElement("button");
      card.type = "button";
      card.className = "sample-card";

      const preview = document.createElement("span");
      preview.className = "sample-preview";
      preview.dataset.preview = sample.id;
      const skeleton = document.createElement("span");
      skeleton.className = "sample-skeleton";
      preview.append(skeleton);

      const body = document.createElement("span");
      body.className = "sample-card-body";
      const label = document.createElement("span");
      label.className = "sample-label";
      label.textContent = tr(sample.label);
      const code = document.createElement("code");
      appendSampleCode(code, sample);
      body.append(label, code);
      card.append(preview, body);

      card.addEventListener("click", () => {
        formatSelect.value = sample.format;
        sourceInput.value = sample.input;
        syncPartialAvailability();
        updateSourceHighlight();
        samplesDialog.close();
        scheduleRenderNow();
        sourceInput.focus();
      });
      grid.append(card);
    }
    section.append(title, grid);
    samplesContent.append(section);
  }
}

async function renderSamplePreviews() {
  const currentEngine = await ensureEngine();
  currentEngine.setDefaultMathFont(fontIds[fontSelect.value] ?? fontIds.latinmodern);
  for (const sample of SAMPLES) {
    const slot = samplesContent.querySelector(`[data-preview="${sample.id}"]`);
    if (!slot) {
      continue;
    }
    const key = `${sample.format}\u0000${sample.input}\u0000${fontSelect.value}`;
    if (previewCache.has(key)) {
      slot.innerHTML = previewCache.get(key);
      continue;
    }
    try {
      const { svg } = currentEngine.renderSvg(sample.input, { display: true, format: sample.format }, 22);
      previewCache.set(key, svg);
      if (slot.isConnected) {
        slot.innerHTML = svg;
      }
    } catch {
      const failed = `<span class="sample-error">${tr("Invalid input")}</span>`;
      previewCache.set(key, failed);
      if (slot.isConnected) {
        slot.innerHTML = failed;
      }
    }
  }
}

function openSamplesDialog() {
  if (samplesDialog.open) {
    return;
  }
  if (!samplesBuilt) {
    buildSamplesDialog();
    samplesBuilt = true;
  }
  samplesDialog.showModal();
  renderSamplePreviews().catch((error) => setError(error));
}

openSamplesButton.addEventListener("click", openSamplesDialog);
closeSamplesButton.addEventListener("click", () => samplesDialog.close());
samplesDialog.addEventListener("click", (event) => {
  if (event.target === samplesDialog) {
    samplesDialog.close();
  }
});

/* Engine */

let enginePromise = null;

async function createEngine() {
  await init();
  const instance = new MathwrightEngine();
  const fonts = [
    ["latinmodern", "LM Math", "fonts/latinmodern-math.otf"],
    ["stix", "STIX Two Math", "fonts/STIXTwoMath-Regular.otf"],
  ];
  for (const [key, name, path] of fonts) {
    const url = new URL(path, assetBase);
    const response = await fetch(url);
    if (!response.ok) {
      throw new Error(`cannot load ${url}: HTTP ${response.status}`);
    }
    const data = new Uint8Array(await response.arrayBuffer());
    fontIds[key] = instance.registerFont(name, data);
  }
  instance.setDefaultMathFont(fontIds[fontSelect.value] ?? fontIds.latinmodern);
  engine = instance;
  return engine;
}

function ensureEngine() {
  if (engine) {
    return Promise.resolve(engine);
  }
  if (!enginePromise) {
    enginePromise = createEngine().catch((error) => {
      enginePromise = null;
      throw error;
    });
  }
  return enginePromise;
}

function options() {
  return {
    display: displayInput.checked,
    format: formatSelect.value,
    pdfText: pdfTextInput?.checked ?? false,
  };
}

function pxPerEm() {
  const value = Number(sizeInput.value);
  return Number.isFinite(value) && value > 0 ? value : 32;
}

function mergeWarnings(...groups) {
  const seen = new Set();
  const merged = [];
  for (const group of groups) {
    if (!Array.isArray(group)) {
      continue;
    }
    for (const warning of group) {
      if (!warning) {
        continue;
      }
      const key = JSON.stringify([
        warning.code,
        warning.message,
        warning.span?.start,
        warning.span?.end,
      ]);
      if (seen.has(key)) {
        continue;
      }
      seen.add(key);
      merged.push(warning);
    }
  }
  return merged;
}

function clearError() {
  errorBox.textContent = "";
}

function setError(error) {
  const parts = [error?.name || tr("Error")];
  if (error?.code !== undefined) {
    parts.push(`${tr("code")} ${error.code}`);
  }
  if (error?.kind !== undefined) {
    parts.push(String(error.kind));
  }
  if (error?.span?.start !== undefined) {
    parts.push(`${tr("offset")} ${error.span.start}`);
  }
  errorBox.textContent = `${parts.join(", ")}: ${error?.message || String(error)}`;
}

function download(name, blob) {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

const MAX_SHARE_URL_LENGTH = 4000;
let shareUrlTimer = null;

function canonicalShareUrl() {
  const params = new URLSearchParams();
  if (sourceInput.value !== "") {
    params.set("source", sourceInput.value);
  }
  params.set("format", formatSelect.value);
  if (!displayInput.checked) {
    params.set("display", "0");
  }
  const size = Number(sizeInput.value);
  if (Number.isFinite(size) && size !== 32) {
    params.set("size", String(size));
  }
  const query = params.toString();
  return `${window.location.origin}${window.location.pathname}${query ? `?${query}` : ""}`;
}

function scheduleUrlSync() {
  clearTimeout(shareUrlTimer);
  shareUrlTimer = setTimeout(() => {
    shareUrlTimer = null;
    const url = canonicalShareUrl();
    if (url.length > MAX_SHARE_URL_LENGTH * 2) {
      return;
    }
    try {
      window.history.replaceState(null, "", url);
    } catch {
      // Ignore browsers that reject unusually long history URLs.
    }
  }, 250);
}

async function shareCurrentLink() {
  const url = canonicalShareUrl();
  if (url.length > MAX_SHARE_URL_LENGTH) {
    flashButton(shareLinkButton, "link", tr("Link is too long"), 2600);
    return;
  }
  if (typeof navigator.share === "function") {
    try {
      await navigator.share({
        title: "Mathwright",
        text: sourceInput.value,
        url,
      });
      return;
    } catch (error) {
      if (error?.name === "AbortError") {
        return;
      }
    }
  }
  const copied = await copyText(url);
  if (copied) {
    flashButton(shareLinkButton, "check", tr("Link copied"));
  } else {
    flashButton(shareLinkButton, "link", tr("Copy link failed"), 2200);
  }
}

async function copyText(text) {
  if (navigator.clipboard?.writeText) {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      // Fall back to a temporary textarea when clipboard access is denied.
    }
  }
  const area = document.createElement("textarea");
  area.value = text;
  area.setAttribute("readonly", "");
  area.style.position = "fixed";
  area.style.top = "0";
  area.style.left = "0";
  area.style.opacity = "0";
  document.body.appendChild(area);
  area.select();
  let copied = false;
  try {
    copied = document.execCommand("copy");
  } catch {
    copied = false;
  }
  area.remove();
  return copied;
}

function flashButton(button, iconName, label, duration = 1400) {
  if (button.dataset.flashing === "1") {
    return;
  }
  button.dataset.flashing = "1";
  const original = button.innerHTML;
  button.innerHTML = `${icon(iconName)}<span>${label}</span>`;
  setTimeout(() => {
    if (button.isConnected) {
      button.innerHTML = original;
    }
    button.dataset.flashing = "0";
  }, duration);
}

/* Stage plumbing */

function setStageTools(elements) {
  stageTools.replaceChildren(...elements);
  stageTools.classList.toggle("hidden", elements.length === 0);
}

function resetStage() {
  if (activeColorPicker) {
    activeColorPicker.close();
    activeColorPicker = null;
  }
  if (activeCodeCleanup) {
    activeCodeCleanup();
    activeCodeCleanup = null;
  }
  if (activeCanvas) {
    activeCanvas.cleanup();
    activeCanvas = null;
  }
  if (canvasInkRaf) {
    cancelAnimationFrame(canvasInkRaf);
    canvasInkRaf = 0;
  }
  stageTools.replaceChildren();
  stageTools.classList.add("hidden");
  stage.className = "stage";
  stage.replaceChildren();
}

function renderMessageStage(text) {
  resetStage();
  const message = document.createElement("p");
  message.className = "stage-message";
  message.textContent = text;
  stage.append(message);
}

function selectElementText(element) {
  const range = document.createRange();
  range.selectNodeContents(element);
  const selection = window.getSelection();
  if (!selection) {
    return;
  }
  selection.removeAllRanges();
  selection.addRange(range);
}

function selectedTextIn(element) {
  const selection = window.getSelection();
  if (!selection || selection.isCollapsed || selection.rangeCount === 0) {
    return "";
  }
  if (!element.contains(selection.anchorNode) || !element.contains(selection.focusNode)) {
    return "";
  }
  return selection.toString();
}

function renderCodeStage(text, label) {
  resetStage();
  stage.classList.add("code-stage");
  const pre = document.createElement("pre");
  pre.className = "code-block";
  pre.tabIndex = 0;
  pre.setAttribute("aria-label", label ? (isRu ? `${tr(label)}: вывод` : `${label} output`) : tr("Text output"));
  pre.textContent = text;
  pre.addEventListener("keydown", (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "a") {
      event.preventDefault();
      selectElementText(pre);
      updateCopyLabel();
    }
  });
  stage.append(pre);

  const tools = [];
  if (label) {
    const title = document.createElement("span");
    title.className = "tool-label";
    title.textContent = label;
    tools.push(title);
  }

  const actions = document.createElement("div");
  actions.className = "tool-group";

  const selectAllButton = document.createElement("button");
  selectAllButton.type = "button";
  selectAllButton.className = "soft-button tool-button";
  selectAllButton.innerHTML = `${icon("selectAll")}<span>${tr("Select all")}</span>`;
  selectAllButton.addEventListener("click", () => {
    pre.focus({ preventScroll: true });
    selectElementText(pre);
    updateCopyLabel();
  });

  const copyButton = document.createElement("button");
  copyButton.type = "button";
  copyButton.className = "soft-button tool-button";
  copyButton.innerHTML = `${icon("copy")}<span>${tr("Copy all")}</span>`;
  let pendingSelection = null;

  function updateCopyLabel() {
    if (copyButton.dataset.flashing === "1") {
      return;
    }
    const selected = selectedTextIn(pre);
    const span = copyButton.querySelector("span");
    if (span) {
      span.textContent = selected && selected !== text ? tr("Copy selection") : tr("Copy all");
    }
  }

  copyButton.addEventListener("pointerdown", () => {
    pendingSelection = selectedTextIn(pre);
  });
  copyButton.addEventListener("mousedown", (event) => {
    event.preventDefault();
  });
  copyButton.addEventListener("click", async () => {
    const selected = pendingSelection ?? selectedTextIn(pre);
    pendingSelection = null;
    const copied = await copyText(selected || text);
    if (copied) {
      flashButton(copyButton, "check", tr("Copied"));
      setTimeout(updateCopyLabel, 1450);
    } else {
      selectElementText(pre);
      flashButton(copyButton, "copy", tr("Press Ctrl+C"), 2200);
      setTimeout(updateCopyLabel, 2250);
    }
  });

  actions.append(selectAllButton, copyButton);
  tools.push(actions);
  setStageTools(tools);

  const onSelectionChange = () => updateCopyLabel();
  document.addEventListener("selectionchange", onSelectionChange);
  activeCodeCleanup = () => document.removeEventListener("selectionchange", onSelectionChange);
  updateCopyLabel();
}

function renderSvgStage(svg) {
  resetStage();
  stage.classList.add("svg-stage");
  stage.innerHTML = svg;
}

function backgroundLuminance(color) {
  const match = /^#([0-9a-f]{6})$/i.exec(color);
  if (!match) {
    return 1;
  }
  const value = Number.parseInt(match[1], 16);
  const linear = [(value >> 16) & 255, (value >> 8) & 255, value & 255].map((channel) => {
    const srgb = channel / 255;
    return srgb <= 0.04045 ? srgb / 12.92 : ((srgb + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2];
}

function resolvePngBackground() {
  if (pngBackgroundMode === "transparent") {
    return null;
  }
  if (pngBackgroundMode === "dark") {
    return "#0f172a";
  }
  if (pngBackgroundMode === "custom") {
    return /^#[0-9a-f]{6}$/i.test(pngCustomBackground) ? pngCustomBackground : "#f5f3ff";
  }
  return "#ffffff";
}

function pngInkFor(background) {
  if (background === null) {
    return "#000000";
  }
  return backgroundLuminance(background) < 0.179 ? "#ffffff" : "#000000";
}


const COLOR_PRESETS = [
  "#11100d",
  "#f4eee2",
  "#2563eb",
  "#dc2626",
  "#16a34a",
  "#d97706",
  "#7c3aed",
  "#0891b2",
  "#db2777",
  "#64748b",
  "#000000",
  "#ffffff",
  "#f5f3ff",
  "#1b2330",
];

function normalizeHexColor(value) {
  const raw = String(value ?? "").trim();
  if (!raw) return null;
  const candidate = raw.startsWith("#") ? raw : `#${raw}`;
  const short = /^#([0-9a-f]{3})$/i.exec(candidate);
  if (short) {
    return `#${[...short[1]].map((char) => char + char).join("").toLowerCase()}`;
  }
  const full = /^#([0-9a-f]{6})$/i.exec(candidate);
  return full ? `#${full[1].toLowerCase()}` : null;
}

function createColorPicker({ value, ariaLabel, onChange }) {
  let current = normalizeHexColor(value) ?? "#000000";
  let open = false;
  let picker = null;

  const root = document.createElement("div");
  root.className = "color-picker";

  const trigger = document.createElement("button");
  trigger.type = "button";
  trigger.className = "color-input color-picker__trigger";
  trigger.setAttribute("aria-label", ariaLabel);
  trigger.setAttribute("aria-haspopup", "dialog");
  trigger.setAttribute("aria-expanded", "false");
  trigger.title = ariaLabel;

  const swatch = document.createElement("span");
  swatch.className = "color-picker__swatch";
  swatch.setAttribute("aria-hidden", "true");
  trigger.append(swatch);

  const popover = document.createElement("div");
  popover.className = "color-popover";
  popover.hidden = true;
  popover.setAttribute("role", "dialog");
  popover.setAttribute("aria-label", ariaLabel);

  const title = document.createElement("span");
  title.className = "color-popover__title";
  title.textContent = tr("Choose color");

  const palette = document.createElement("div");
  palette.className = "color-popover__swatches";
  const swatches = COLOR_PRESETS.map((color) => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "color-swatch";
    button.dataset.color = color;
    button.style.backgroundColor = color;
    button.title = color;
    button.setAttribute("aria-label", `${tr("Choose color")} ${color}`);
    button.addEventListener("click", () => {
      applyColor(color, true, false);
      closePopover(true);
    });
    palette.append(button);
    return button;
  });

  const hexRow = document.createElement("label");
  hexRow.className = "color-popover__hex-row";
  const hexLabel = document.createElement("span");
  hexLabel.textContent = "HEX";
  const hexInput = document.createElement("input");
  hexInput.type = "text";
  hexInput.className = "color-popover__hex";
  hexInput.value = current;
  hexInput.maxLength = 7;
  hexInput.autocomplete = "off";
  hexInput.spellcheck = false;
  hexInput.setAttribute("aria-label", tr("Hex color"));
  hexRow.append(hexLabel, hexInput);

  popover.append(title, palette, hexRow);
  root.append(trigger, popover);

  function sync(next = current) {
    swatch.style.backgroundColor = next;
    trigger.dataset.color = next;
    hexInput.value = next;
    hexInput.removeAttribute("aria-invalid");
    for (const button of swatches) {
      button.setAttribute("aria-pressed", String(button.dataset.color === next));
    }
  }

  function applyColor(next, notify, syncInput = true) {
    const color = normalizeHexColor(next);
    if (!color) return false;
    current = color;
    swatch.style.backgroundColor = color;
    trigger.dataset.color = color;
    if (syncInput) hexInput.value = color;
    hexInput.removeAttribute("aria-invalid");
    for (const button of swatches) {
      button.setAttribute("aria-pressed", String(button.dataset.color === color));
    }
    if (notify) onChange(color);
    return true;
  }

  function positionPopover() {
    if (!open) return;
    const triggerRect = trigger.getBoundingClientRect();
    const popoverRect = popover.getBoundingClientRect();
    const margin = 8;
    const gap = 6;
    const maxLeft = Math.max(margin, window.innerWidth - popoverRect.width - margin);
    const left = Math.min(Math.max(margin, triggerRect.right - popoverRect.width), maxLeft);
    let top = triggerRect.bottom + gap;
    if (top + popoverRect.height > window.innerHeight - margin) {
      top = triggerRect.top - popoverRect.height - gap;
    }
    const maxTop = Math.max(margin, window.innerHeight - popoverRect.height - margin);
    top = Math.min(Math.max(margin, top), maxTop);
    popover.style.left = `${Math.round(left)}px`;
    popover.style.top = `${Math.round(top)}px`;
  }

  function onOutsidePointerDown(event) {
    if (root.contains(event.target)) return;
    closePopover(false);
  }

  function onDocumentKeyDown(event) {
    if (event.key === "Escape") {
      event.preventDefault();
      closePopover(true);
    }
  }

  function onViewportChange() {
    if (!open) return;
    if (!root.isConnected) {
      closePopover(false);
      return;
    }
    positionPopover();
  }

  function closePopover(restoreFocus = false) {
    if (!open) return;
    open = false;
    popover.hidden = true;
    trigger.setAttribute("aria-expanded", "false");
    document.removeEventListener("pointerdown", onOutsidePointerDown, true);
    document.removeEventListener("keydown", onDocumentKeyDown);
    window.removeEventListener("resize", onViewportChange);
    window.removeEventListener("scroll", onViewportChange, true);
    if (activeColorPicker === picker) activeColorPicker = null;
    if (restoreFocus) trigger.focus({ preventScroll: true });
  }

  function openPopover() {
    if (open) return;
    if (activeColorPicker) activeColorPicker.close();
    open = true;
    popover.hidden = false;
    trigger.setAttribute("aria-expanded", "true");
    activeColorPicker = picker;
    sync();
    positionPopover();
    document.addEventListener("pointerdown", onOutsidePointerDown, true);
    document.addEventListener("keydown", onDocumentKeyDown);
    window.addEventListener("resize", onViewportChange);
    window.addEventListener("scroll", onViewportChange, true);
    const selected = swatches.find((button) => button.getAttribute("aria-pressed") === "true") ?? swatches[0];
    selected.focus({ preventScroll: true });
  }

  trigger.addEventListener("click", () => {
    if (open) closePopover(false);
    else openPopover();
  });
  hexInput.addEventListener("input", () => {
    const color = normalizeHexColor(hexInput.value);
    hexInput.toggleAttribute("aria-invalid", !color);
    if (!color) return;
    applyColor(color, true, false);
  });
  hexInput.addEventListener("blur", () => {
    sync();
  });
  hexInput.addEventListener("keydown", (event) => {
    if (event.key !== "Enter") return;
    const color = normalizeHexColor(hexInput.value);
    if (!color) return;
    event.preventDefault();
    applyColor(color, true, true);
    closePopover(true);
  });

  sync();
  picker = {
    root,
    close: () => closePopover(false),
    setValue(next) {
      const color = normalizeHexColor(next);
      if (!color) return;
      current = color;
      sync();
    },
    get value() {
      return current;
    },
  };
  return picker;
}

function createPngBackgroundControls(onChange) {
  const group = document.createElement("div");
  group.className = "tool-group";
  const label = document.createElement("label");
  label.className = "select-inline";
  const text = document.createElement("span");
  text.textContent = tr("Background");
  const select = document.createElement("select");
  select.setAttribute("aria-label", tr("PNG background"));
  select.title = tr("Opaque dark backgrounds switch the default ink to white");
  for (const [value, optionLabel] of [
    ["transparent", "Transparent"],
    ["white", "White"],
    ["dark", "Dark"],
    ["custom", "Custom"],
  ]) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = tr(optionLabel);
    select.append(option);
  }
  select.value = pngBackgroundMode;
  const colorPicker = createColorPicker({
    value: /^#[0-9a-f]{6}$/i.test(pngCustomBackground) ? pngCustomBackground : "#f5f3ff",
    ariaLabel: tr("Custom PNG background color"),
    onChange: (color) => {
      pngCustomBackground = color;
      onChange();
    },
  });
  colorPicker.root.classList.toggle("hidden", pngBackgroundMode !== "custom");
  select.addEventListener("change", () => {
    pngBackgroundMode = select.value;
    colorPicker.root.classList.toggle("hidden", pngBackgroundMode !== "custom");
    if (pngBackgroundMode === "custom" && /^#[0-9a-f]{6}$/i.test(pngCustomBackground)) {
      colorPicker.setValue(pngCustomBackground);
    }
    if (pngBackgroundMode !== "custom") {
      colorPicker.close();
    }
    onChange();
  });
  label.append(text, select);
  group.append(label, colorPicker.root);
  return group;
}

function renderPngStage(result, image) {
  resetStage();
  stage.classList.add("png-stage");
  const img = document.createElement("img");
  img.alt = tr("Rasterized formula");
  const paper = document.createElement("div");
  paper.className = "png-paper";
  paper.append(img);
  stage.append(paper);

  let paintSequence = 0;

  function paint(bitmap, background) {
    paper.classList.toggle("is-transparent", background === null);
    paper.style.background = background ?? "";
    img.src = toCanvas(bitmap, background).toDataURL("image/png");
  }

  async function refresh() {
    const sequence = ++paintSequence;
    const background = resolvePngBackground();
    try {
      const bitmap = await ensurePngFor(result, background);
      if (sequence !== paintSequence || currentResult() !== result || !img.isConnected || !bitmap) {
        return;
      }
      paint(bitmap, background);
    } catch (error) {
      if (currentResult() === result) {
        setError(error);
      }
    }
  }

  setStageTools([createPngBackgroundControls(refresh)]);
  paint(image, resolvePngBackground());
}

function renderJsonStage(value, fallback, label) {
  if (value === null || value === undefined) {
    renderCodeStage(fallback, label);
    return;
  }
  renderCodeStage(JSON.stringify(value, null, 2), label);
}

function renderFontsStage(inspection) {
  const report = inspection?.fonts;
  if (!report) {
    renderCodeStage(tr("No font metrics available for this input"), tr("Fonts"));
    return;
  }
  resetStage();
  stage.classList.add("table-stage");
  const wrap = document.createElement("div");
  wrap.className = "fonts-report";
  const summary = document.createElement("p");
  summary.textContent = isRu
    ? `схема ${report.schema_version} · математика по умолчанию ${report.default_math_font_id ?? "нет"} · ` +
      `текст по умолчанию ${report.default_text_font_id ?? "нет"} · шрифтов: ${report.fonts.length}`
    : `schema ${report.schema_version} · default math ${report.default_math_font_id ?? "none"} · ` +
      `default text ${report.default_text_font_id ?? "none"} · ${report.fonts.length} font(s)`;
  const table = document.createElement("table");
  const header = document.createElement("tr");
  for (const label of [
    "font",
    "fingerprint",
    "upem",
    "glyphs",
    "code points",
    "variants",
    "assemblies",
    "covered / requested",
  ]) {
    const th = document.createElement("th");
    th.textContent = tr(label);
    header.appendChild(th);
  }
  table.appendChild(header);
  for (const font of report.fonts) {
    const coverage = font.coverage ?? [];
    const covered = coverage.filter((entry) => entry.covered).length;
    const row = document.createElement("tr");
    for (const value of [
      font.name,
      font.fingerprint,
      font.units_per_em,
      font.glyph_count,
      font.code_point_count,
      font.variant_count,
      font.assembly_count,
      `${covered} / ${coverage.length}`,
    ]) {
      const td = document.createElement("td");
      td.textContent = String(value);
      row.appendChild(td);
    }
    table.appendChild(row);
  }
  wrap.replaceChildren(summary, table);
  stage.replaceChildren(wrap);
}

/* Canvas */

function resolveCanvasInk() {
  if (canvasInkMode === "black") {
    return "#000000";
  }
  if (canvasInkMode === "white") {
    return "#ffffff";
  }
  if (canvasInkMode === "custom") {
    return canvasCustomInk;
  }
  return getComputedStyle(document.documentElement).getPropertyValue("--ink").trim() || "#1b2330";
}

async function canvasCommands(result, color) {
  if (color.toUpperCase() === "#000000" && result.commands) {
    return result.commands;
  }
  if (!result.canvasCommandCache) {
    result.canvasCommandCache = new Map();
  }
  if (result.canvasCommandCache.has(color)) {
    return result.canvasCommandCache.get(color);
  }
  const currentEngine = await ensureEngine();
  if (result.font && fontIds[result.font]) {
    currentEngine.setDefaultMathFont(fontIds[result.font]);
  }
  const commands = currentEngine.sceneToCommands(result.source, { ...result.opts, color }, result.px);
  result.canvasCommandCache.set(color, commands);
  return commands;
}

function canvasRenderScale(total, commands) {
  const dpr = window.devicePixelRatio || 1;
  const maxDimension = 4096;
  const maxPixels = 16 * 1024 * 1024;
  const area = Math.max(1, commands.width * commands.height);
  const dimensionLimit = Math.min(maxDimension / commands.width, maxDimension / commands.height);
  const pixelLimit = Math.sqrt(maxPixels / area);
  return Math.max(0.05, Math.min(dpr * Math.max(total, 0.01), dimensionLimit, pixelLimit));
}

function paintCanvas(canvas, commands, scale) {
  const pixelWidth = Math.max(1, Math.ceil(commands.width * scale));
  const pixelHeight = Math.max(1, Math.ceil(commands.height * scale));
  if (canvas.width !== pixelWidth || canvas.height !== pixelHeight) {
    canvas.width = pixelWidth;
    canvas.height = pixelHeight;
  }
  canvas.style.width = `${commands.width}px`;
  canvas.style.height = `${commands.height}px`;
  const ctx = canvas.getContext("2d");
  ctx.setTransform(scale, 0, 0, scale, 0, 0);
  ctx.clearRect(0, 0, commands.width, commands.height);
  for (const item of commands.items) {
    const path = new Path2D(item.d);
    if (item.fill) {
      ctx.fillStyle = item.fill;
      ctx.fill(path);
    }
    if (item.stroke) {
      ctx.strokeStyle = item.stroke;
      ctx.lineWidth = item.stroke_width ?? 1;
      ctx.stroke(path);
    }
  }
}

async function refreshActiveCanvasInk() {
  const active = activeCanvas;
  if (!active) {
    return;
  }
  const color = resolveCanvasInk();
  try {
    const commands = await canvasCommands(active.result, color);
    if (activeCanvas !== active || !active.canvas.isConnected || resolveCanvasInk() !== color) {
      return;
    }
    active.updateCommands(commands);
  } catch (error) {
    if (activeCanvas === active) {
      setError(error);
    }
  }
}

function refreshThemeCanvas() {
  if (activeCanvas && canvasInkMode === "theme") {
    refreshActiveCanvasInk();
  }
}

function mountCanvas(result, commands) {
  resetStage();
  stage.classList.add("canvas-stage");

  const viewport = document.createElement("div");
  viewport.className = "canvas-viewport";
  viewport.tabIndex = 0;
  viewport.setAttribute(
    "aria-label",
    tr("Canvas preview. Drag to pan, use the zoom controls or plus and minus keys to zoom, and press 0 to reset."),
  );
  const pan = document.createElement("div");
  pan.className = "canvas-pan";
  const canvas = document.createElement("canvas");
  canvas.draggable = false;
  pan.append(canvas);
  viewport.append(pan);
  stage.append(viewport);

  const view = { zoom: 1, tx: 0, ty: 0 };
  let fitScale = 1;
  let panState = null;
  let currentCommands = commands;
  let paintRaf = 0;

  const zoomGroup = document.createElement("div");
  zoomGroup.className = "tool-group";
  zoomGroup.setAttribute("role", "group");
  zoomGroup.setAttribute("aria-label", tr("Canvas zoom"));

  function toolIconButton(name, label, onClick) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "icon-button";
    button.title = label;
    button.setAttribute("aria-label", label);
    button.innerHTML = icon(name);
    button.addEventListener("click", onClick);
    return button;
  }

  const zoomOut = toolIconButton("minus", tr("Zoom out"), () => setZoom(view.zoom / 1.25));
  const zoomValue = document.createElement("span");
  zoomValue.className = "zoom-value";
  const zoomIn = toolIconButton("plus", tr("Zoom in"), () => setZoom(view.zoom * 1.25));
  const reset = document.createElement("button");
  reset.type = "button";
  reset.className = "soft-button tool-button";
  reset.title = tr("Fit formula and reset view");
  reset.innerHTML = `${icon("fit")}<span>${tr("Reset")}</span>`;
  reset.addEventListener("click", resetView);
  zoomGroup.append(zoomOut, zoomValue, zoomIn, reset);

  const inkGroup = document.createElement("div");
  inkGroup.className = "tool-group";
  const inkLabel = document.createElement("label");
  inkLabel.className = "select-inline";
  const inkText = document.createElement("span");
  inkText.textContent = tr("Ink");
  const inkSelect = document.createElement("select");
  inkSelect.setAttribute("aria-label", tr("Canvas ink color"));
  for (const [value, label] of [
    ["theme", "Theme"],
    ["black", "Black"],
    ["white", "White"],
    ["custom", "Custom"],
  ]) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = label;
    inkSelect.append(option);
  }
  inkSelect.value = canvasInkMode;
  inkLabel.append(inkText, inkSelect);
  const colorPicker = createColorPicker({
    value: /^#[0-9a-f]{6}$/i.test(canvasCustomInk) ? canvasCustomInk : "#1b2330",
    ariaLabel: tr("Custom canvas ink color"),
    onChange: (color) => {
      canvasCustomInk = color;
      if (canvasInkMode !== "custom" || activeCanvas?.result !== result || canvasInkRaf) {
        return;
      }
      canvasInkRaf = requestAnimationFrame(() => {
        canvasInkRaf = 0;
        if (activeCanvas?.result === result) {
          refreshActiveCanvasInk();
        }
      });
    },
  });
  colorPicker.root.classList.toggle("hidden", canvasInkMode !== "custom");
  inkGroup.append(inkLabel, colorPicker.root);
  setStageTools([zoomGroup, inkGroup]);

  const clampZoom = (value) => Math.min(6, Math.max(0.25, value));

  function computeFit() {
    const width = viewport.clientWidth || 320;
    const height = viewport.clientHeight || 320;
    const margin = 32;
    return Math.max(0.05, Math.min(1, (width - margin) / commands.width, (height - margin) / commands.height));
  }

  function applyTransform() {
    const total = fitScale * view.zoom;
    pan.style.transform = `translate(${view.tx}px, ${view.ty}px) scale(${total})`;
    zoomValue.textContent = `${Math.round(total * 100)}%`;
    zoomOut.disabled = view.zoom <= 0.2501;
    zoomIn.disabled = view.zoom >= 5.999;
    reset.disabled = view.zoom === 1 && view.tx === 0 && view.ty === 0;
  }

  function repaintNow() {
    paintCanvas(canvas, currentCommands, canvasRenderScale(fitScale * view.zoom, currentCommands));
  }

  function scheduleRepaint() {
    if (paintRaf) {
      return;
    }
    paintRaf = requestAnimationFrame(() => {
      paintRaf = 0;
      if (canvas.isConnected) {
        repaintNow();
      }
    });
  }

  function setZoom(next) {
    view.zoom = clampZoom(next);
    applyTransform();
    scheduleRepaint();
  }

  function resetView() {
    fitScale = computeFit();
    view.zoom = 1;
    view.tx = 0;
    view.ty = 0;
    applyTransform();
    scheduleRepaint();
  }

  fitScale = computeFit();
  applyTransform();
  repaintNow();

  viewport.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) {
      return;
    }
    event.preventDefault();
    viewport.focus({ preventScroll: true });
    panState = {
      id: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      tx: view.tx,
      ty: view.ty,
    };
    viewport.setPointerCapture(event.pointerId);
    viewport.classList.add("is-panning");
  });
  viewport.addEventListener("pointermove", (event) => {
    if (!panState || event.pointerId !== panState.id) {
      return;
    }
    view.tx = panState.tx + (event.clientX - panState.startX);
    view.ty = panState.ty + (event.clientY - panState.startY);
    applyTransform();
  });
  function endPan(event) {
    if (!panState || event.pointerId !== panState.id) {
      return;
    }
    panState = null;
    viewport.classList.remove("is-panning");
    if (viewport.hasPointerCapture(event.pointerId)) {
      viewport.releasePointerCapture(event.pointerId);
    }
  }
  viewport.addEventListener("pointerup", endPan);
  viewport.addEventListener("pointercancel", endPan);
  viewport.addEventListener("lostpointercapture", () => {
    panState = null;
    viewport.classList.remove("is-panning");
  });
  viewport.addEventListener("dblclick", resetView);
  viewport.addEventListener(
    "wheel",
    (event) => {
      if (!event.ctrlKey && !event.metaKey) {
        return;
      }
      event.preventDefault();
      setZoom(view.zoom * (event.deltaY < 0 ? 1.12 : 1 / 1.12));
    },
    { passive: false },
  );
  viewport.addEventListener("keydown", (event) => {
    if (event.key === "+" || event.key === "=") {
      event.preventDefault();
      setZoom(view.zoom * 1.25);
    } else if (event.key === "-" || event.key === "_") {
      event.preventDefault();
      setZoom(view.zoom / 1.25);
    } else if (event.key === "0") {
      event.preventDefault();
      resetView();
    }
  });

  inkSelect.addEventListener("change", () => {
    canvasInkMode = inkSelect.value;
    colorPicker.root.classList.toggle("hidden", canvasInkMode !== "custom");
    if (canvasInkMode !== "custom") {
      colorPicker.close();
    }
    if (activeCanvas?.result === result) {
      refreshActiveCanvasInk();
    }
  });

  const resizeObserver = new ResizeObserver(() => {
    if (!viewport.isConnected) {
      return;
    }
    fitScale = computeFit();
    applyTransform();
    scheduleRepaint();
  });
  resizeObserver.observe(viewport);

  activeCanvas = {
    result,
    canvas,
    updateCommands(nextCommands) {
      currentCommands = nextCommands;
      if (canvas.isConnected) {
        repaintNow();
      }
    },
    cleanup() {
      resizeObserver.disconnect();
      if (paintRaf) {
        cancelAnimationFrame(paintRaf);
        paintRaf = 0;
      }
    },
  };
}

async function renderCanvasStage(result, sequence) {
  const commands = await canvasCommands(result, resolveCanvasInk());
  if (sequence !== stageSequence || activeTab !== "canvas" || currentResult() !== result) {
    return;
  }
  mountCanvas(result, commands);
}

/* Rendering pipeline */

async function sha256Hex(bytes) {
  if (!globalThis.crypto?.subtle) {
    return null;
  }
  const digest = await globalThis.crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function artifactMeta(bytes) {
  return { bytes: bytes.length, sha256: await sha256Hex(bytes) };
}

async function ensurePngFor(result, background = resolvePngBackground()) {
  if (!result || result.error) {
    return null;
  }
  const ink = pngInkFor(background);
  if (!result.pngRasters) {
    result.pngRasters = new Map();
  }
  if (result.pngRasters.has(ink)) {
    result.rgba = result.pngRasters.get(ink);
    return result.rgba;
  }
  const currentEngine = await ensureEngine();
  if (result.font && fontIds[result.font]) {
    currentEngine.setDefaultMathFont(fontIds[result.font]);
  }
  const opts = ink === "#000000" ? result.opts : { ...result.opts, color: ink };
  const image = currentEngine.renderRgba(result.source, opts, result.px);
  result.pngRasters.set(ink, image);
  result.rgba = image;
  return image;
}

async function ensurePdfFor(result) {
  if (!result || result.error) {
    return null;
  }
  if (!result.pdf) {
    const currentEngine = await ensureEngine();
    if (result.font && fontIds[result.font]) {
      currentEngine.setDefaultMathFont(fontIds[result.font]);
    }
    result.pdf = currentEngine.renderPdf(result.source, result.opts, result.px);
  }
  return result.pdf;
}

async function computeExports(result) {
  const encoder = new TextEncoder();
  const exportsData = {};
  exportsData.svg = await artifactMeta(encoder.encode(result.svg.svg));
  const pdf = await ensurePdfFor(result);
  exportsData.pdf = await artifactMeta(new Uint8Array(pdf));
  exportsData.mathml = await artifactMeta(encoder.encode(result.mathml.mathml));
  exportsData.commands = {
    items: result.commands.items.length,
    ...(await artifactMeta(encoder.encode(JSON.stringify(result.commands)))),
  };
  if (result.rgba) {
    exportsData.png = {
      width: result.rgba.width,
      height: result.rgba.height,
      row_stride: result.rgba.row_stride,
      pixel_format: result.rgba.pixel_format,
      color_space: result.rgba.color_space,
      premultiplied: result.rgba.premultiplied,
      bytes: result.rgba.data.byteLength ?? result.rgba.data.length ?? 0,
    };
  }
  return exportsData;
}

function scheduleRender() {
  clearTimeout(liveTimer);
  liveTimer = setTimeout(() => {
    liveTimer = null;
    render();
  }, 180);
}

function scheduleRenderNow() {
  clearTimeout(liveTimer);
  liveTimer = null;
  render();
}

function setMode(mode) {
  activeMode = mode;
  modes.forEach((button) =>
    button.setAttribute("aria-selected", String(button.dataset.mode === mode)),
  );
  tabs.forEach((tab) => tab.classList.toggle("hidden", tab.dataset.mode !== mode));
  if (!tabs.some((tab) => tab.dataset.mode === mode && tab.dataset.tab === activeTab)) {
    activeTab = mode === "render" ? "svg" : "parse";
  }
  tabs.forEach((tab) =>
    tab.setAttribute("aria-selected", String(tab.dataset.tab === activeTab)),
  );
  updateStage();
}

function currentResult() {
  return last && last.error && lastGood ? lastGood : last;
}

function updateStaleIndicator() {
  const failed = Boolean(last?.error);
  const partial = Boolean(last?.partial && !last?.error);
  stageWrap?.classList.toggle("is-stale", failed);
  stageWrap?.classList.toggle("is-partial", partial);
  if (!stageBadge) {
    return;
  }
  stageBadge.classList.toggle("is-partial", partial);
  if (!failed && !partial) {
    stageBadge.classList.add("hidden");
    stageBadge.textContent = "";
    stageBadge.removeAttribute("title");
    return;
  }
  if (partial) {
    const count = last.incomplete?.length ?? 0;
    const label = tr("Partial preview");
    stageBadge.textContent = isRu
      ? `${label} · незавершённых: ${count}`
      : `${label} · ${count} incomplete`;
    stageBadge.title = (last.incomplete ?? [])
      .map((part) => `${part.code}: ${part.message}`)
      .join("\n");
    stageBadge.classList.remove("hidden");
    return;
  }
  const rawKind = String(last.error?.kind || tr("Input")).replace(/_/g, " ");
  const kind = rawKind.charAt(0).toUpperCase() + rawKind.slice(1);
  const badgeSuffix = lastGood
    ? tr("error · showing last valid result")
    : tr("error · no valid result yet");
  stageBadge.textContent = isRu ? `${kind}: ${badgeSuffix}` : `${kind} ${badgeSuffix}`;
  stageBadge.title = last.error?.message || String(last.error);
  stageBadge.classList.remove("hidden");
}

function updateMetrics() {
  const display = currentResult();
  if (!display) {
    metricsBox.textContent = "";
    return;
  }
  const items = [];
  const addMetric = (label, value) => {
    const item = document.createElement("span");
    item.className = "meta-item";
    if (label) {
      const labelNode = document.createElement("span");
      labelNode.className = "meta-label";
      labelNode.textContent = label;
      item.append(labelNode);
    }
    const valueNode = document.createElement("span");
    valueNode.className = "meta-value";
    valueNode.textContent = value;
    item.append(valueNode);
    items.push(item);
  };
  if (last?.error) {
    const status = document.createElement("span");
    status.className = "meta-status";
    status.textContent = lastGood ? tr("last valid result") : tr("input error");
    items.push(status);
  } else if (display.partial && !display.complete) {
    const status = document.createElement("span");
    status.className = "meta-status";
    status.textContent = tr("Partial preview");
    items.push(status);
    addMetric(tr("incomplete"), String(display.incomplete?.length ?? 0));
  }
  addMetric(tr("format"), display.validate?.format || display.format);
  if (display.info) {
    addMetric(tr("width"), `${display.info.width.toFixed(3)} em`);
    addMetric(tr("ascent"), `${display.info.ascent.toFixed(3)} em`);
    addMetric(tr("descent"), `${display.info.descent.toFixed(3)} em`);
  }
  if (display.commands) {
    addMetric(tr("draw commands"), String(display.commands.items.length));
  }
  if (display.inspect?.losses?.length) {
    addMetric(tr("losses"), String(display.inspect.losses.length));
  }
  if (display.validate?.diagnostics?.length) {
    addMetric(tr("diagnostics"), String(display.validate.diagnostics.length));
  }
  if (display.warnings?.length) {
    addMetric(tr("warnings"), String(display.warnings.length));
  }
  metricsBox.replaceChildren(...items);
}

function updateActions() {
  const result = currentResult();
  const valid = Boolean(result && !result.error && result.svg?.svg);
  const partialIncomplete = Boolean(result?.partial && !result.complete);
  copyTexButton.disabled = !valid || partialIncomplete || !result?.tex?.text;
  downloadSvgButton.disabled = !valid;
  downloadPngButton.disabled = !valid || partialIncomplete;
  downloadPdfButton.disabled = !valid || partialIncomplete;
}

async function updateStage() {
  if (!last) {
    return;
  }
  const sequence = ++stageSequence;
  const tab = activeTab;
  const result = currentResult();
  if (!result) {
    resetStage();
    return;
  }
  if (result.partial && !result.complete) {
    if (tab === "svg") {
      renderSvgStage(result.svg.svg);
    } else {
      renderMessageStage(tr("Partial preview shows SVG only"));
    }
    return;
  }
  if (DATA_TABS.has(tab)) {
    const label = tr(DATA_LABELS[tab] || "");
    if (tab === "capabilities") {
      renderJsonStage(result.capabilities, tr("No capabilities available"), label);
    } else if (tab === "validate") {
      renderJsonStage(result.validate, tr("No validation report"), label);
    } else if (tab === "fonts") {
      renderFontsStage(result.inspect);
    } else if (tab === "exports") {
      if (result.error || !result.svg?.svg || !result.commands) {
        renderJsonStage(null, tr("No exports available for an invalid input"), label);
      } else if (!result.exports) {
        renderMessageStage(tr("Computing exports and hashes…"));
        const exportsData = await computeExports(result);
        if (sequence === stageSequence && activeTab === "exports" && currentResult() === result) {
          result.exports = exportsData;
          renderJsonStage(exportsData, tr("No exports available"), label);
        }
      } else {
        renderJsonStage(result.exports, tr("No exports available"), label);
      }
    } else if (tab === "parse") {
      renderJsonStage(result.parse, tr("Parse did not produce IR for this input"), label);
    } else if (tab === "inspect") {
      renderJsonStage(result.inspect, tr("Inspect did not produce a model for this input"), label);
    } else if (tab === "measure") {
      renderJsonStage(result.measure, tr("Measure did not produce metrics for this input"), label);
    }
    return;
  }
  if (last.error && !lastGood) {
    resetStage();
    return;
  }
  if (tab === "svg") {
    renderSvgStage(result.svg.svg);
  } else if (tab === "canvas") {
    await renderCanvasStage(result, sequence);
  } else if (tab === "png") {
    const background = resolvePngBackground();
    const cached = result.pngRasters?.get(pngInkFor(background));
    if (cached) {
      renderPngStage(result, cached);
    } else {
      renderMessageStage(tr("Rendering PNG…"));
      const image = await ensurePngFor(result, background);
      if (sequence !== stageSequence || activeTab !== "png" || currentResult() !== result) {
        return;
      }
      if (image) {
        renderPngStage(result, image);
      }
    }
  } else if (tab === "mathml") {
    renderCodeStage(result.mathml.mathml, "MathML Core");
  }
}

async function render() {
  clearError();
  const sequence = ++renderSequence;
  try {
    const currentEngine = await ensureEngine();
    const opts = options();
    const px = pxPerEm();
    const font = fontSelect.value;
    currentEngine.setDefaultMathFont(fontIds[font] ?? fontIds.latinmodern);
    const source = sourceInput.value;
    const format = formatSelect.value;
    const validate = currentEngine.validate(source, format);
    const capabilities = currentEngine.capabilities();
    let result = { format, validate, capabilities, error: null, source, opts, px, font };
    try {
      const info = currentEngine.layout(source, opts);
      const svg = currentEngine.renderSvg(source, opts, px);
      const commands = currentEngine.sceneToCommands(source, opts, px);
      const mathml = currentEngine.renderMathMl(source, opts);
      const tex = currentEngine.exportText(source, "tex", opts);
      const parse = currentEngine.parse(source, format, opts);
      const inspect = currentEngine.inspect(source, format, opts);
      const measure = currentEngine.measure(source, format, opts);
      result = {
        ...result,
        info,
        svg,
        commands,
        mathml,
        tex,
        parse,
        inspect,
        measure,
        warnings: mergeWarnings(info?.warnings, svg?.warnings, mathml?.warnings),
        rgba: null,
        pdf: null,
        pngRasters: null,
      };
    } catch (error) {
      const partialRequested = Boolean(
        partialInput?.checked && (format === "tex" || format === "typst-math")
      );
      let renderedPartial = false;
      if (partialRequested) {
        try {
          const partialSvg = currentEngine.renderSvgPartial(source, opts, px);
          if (!partialSvg.complete) {
            result = {
              ...result,
              partial: true,
              complete: false,
              incomplete: partialSvg.incomplete,
              info: {
                complete: partialSvg.complete,
                incomplete: partialSvg.incomplete,
                width: partialSvg.width,
                ascent: partialSvg.ascent,
                descent: partialSvg.descent,
                warnings: partialSvg.warnings,
              },
              svg: { svg: partialSvg.svg, warnings: partialSvg.warnings },
              commands: null,
              mathml: null,
              parse: null,
              inspect: null,
              measure: null,
              validate: null,
              warnings: mergeWarnings(partialSvg.warnings),
            };
            renderedPartial = true;
          }
        } catch (partialError) {
          result.error = partialError;
          renderedPartial = true;
        }
      }
      if (!renderedPartial) {
        result.error = error;
      }
    }
    if (sequence !== renderSequence) {
      return;
    }
    last = result;
    if (!result.error && !(result.partial && !result.complete)) {
      lastGood = result;
    }
    updateStaleIndicator();
    updateMetrics();
    updateActions();
    if (last.error) {
      setError(last.error);
    }
    await updateStage();
  } catch (error) {
    if (sequence !== renderSequence) {
      return;
    }
    last = {
      format: formatSelect.value,
      error,
      validate: null,
      capabilities: null,
      source: sourceInput.value,
      opts: options(),
      px: pxPerEm(),
      font: fontSelect.value,
    };
    updateStaleIndicator();
    updateMetrics();
    updateActions();
    setError(error);
    await updateStage();
  }
}

function rgbaBytes(image) {
  const { data } = image;
  if (data instanceof ArrayBuffer) {
    return new Uint8Array(data);
  }
  if (ArrayBuffer.isView(data)) {
    return new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
  }
  return new Uint8Array(data);
}

function toImageData(image) {
  const { width, height } = image;
  const rowStride = image.row_stride ?? width * 4;
  const bytes = rgbaBytes(image);
  if (rowStride === width * 4 && bytes.byteLength >= width * height * 4) {
    return new ImageData(
      new Uint8ClampedArray(bytes.buffer, bytes.byteOffset, width * height * 4),
      width,
      height,
    );
  }
  const rowBytes = width * 4;
  const pixels = new Uint8ClampedArray(rowBytes * height);
  for (let y = 0; y < height; y += 1) {
    const start = y * rowStride;
    pixels.set(bytes.subarray(start, start + rowBytes), y * rowBytes);
  }
  return new ImageData(pixels, width, height);
}

function toCanvas(image, background = null) {
  const imageData = toImageData(image);
  const source = document.createElement("canvas");
  source.width = imageData.width;
  source.height = imageData.height;
  source.getContext("2d").putImageData(imageData, 0, 0);
  if (!background) {
    return source;
  }
  const canvas = document.createElement("canvas");
  canvas.width = imageData.width;
  canvas.height = imageData.height;
  const ctx = canvas.getContext("2d");
  ctx.fillStyle = background;
  ctx.fillRect(0, 0, imageData.width, imageData.height);
  ctx.drawImage(source, 0, 0);
  return canvas;
}

sourceInput.addEventListener("input", () => {
  updateSourceHighlight();
  scheduleUrlSync();
  scheduleRender();
});
sourceInput.addEventListener("scroll", syncSourceScroll);
sourceInput.addEventListener("keydown", (event) => {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    scheduleRenderNow();
  }
});
formatSelect.addEventListener("change", () => {
  syncPartialAvailability();
  updateSourceHighlight();
  scheduleUrlSync();
  scheduleRenderNow();
});
fontSelect.addEventListener("change", scheduleRenderNow);
displayInput.addEventListener("change", () => {
  scheduleUrlSync();
  scheduleRenderNow();
});
partialInput.addEventListener("change", scheduleRenderNow);
pdfTextInput.addEventListener("change", scheduleRenderNow);
sizeInput.addEventListener("change", () => {
  scheduleUrlSync();
  scheduleRenderNow();
});
modes.forEach((button) => {
  button.addEventListener("click", () => setMode(button.dataset.mode || "render"));
});
tabs.forEach((button) => {
  button.addEventListener("click", () => {
    activeTab = button.dataset.tab || "svg";
    tabs.forEach((tab) => tab.setAttribute("aria-selected", String(tab === button)));
    updateStage();
  });
});

shareLinkButton.addEventListener("click", shareCurrentLink);

copyTexButton.addEventListener("click", async () => {
  const result = currentResult();
  const text = result?.tex?.text;
  if (!text) {
    return;
  }
  const copied = await copyText(text);
  if (copied) {
    flashButton(copyTexButton, "check", tr("Copied"));
  } else {
    flashButton(copyTexButton, "copy", tr("Copy failed"), 2200);
  }
});

downloadSvgButton.addEventListener("click", () => {
  const result = currentResult();
  if (!result || result.error || !result.svg?.svg) {
    return;
  }
  download("formula.svg", new Blob([result.svg.svg], { type: "image/svg+xml" }));
});
downloadPngButton.addEventListener("click", async () => {
  const result = currentResult();
  if (!result || result.error) {
    return;
  }
  try {
    const background = resolvePngBackground();
    const image = await ensurePngFor(result, background);
    if (!image) {
      return;
    }
    const canvas = toCanvas(image, background);
    canvas.toBlob((blob) => {
      if (blob) {
        download("formula.png", blob);
      }
    }, "image/png");
  } catch (error) {
    setError(error);
  }
});
downloadPdfButton.addEventListener("click", async () => {
  const result = currentResult();
  if (!result || result.error) {
    return;
  }
  try {
    const pdf = await ensurePdfFor(result);
    if (!pdf) {
      return;
    }
    download("formula.pdf", new Blob([pdf], { type: "application/pdf" }));
  } catch (error) {
    setError(error);
  }
});

await render();
