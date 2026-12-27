"""Dependency-free SVG rendering, desktop and narrow variants."""
from html import escape

from .tasks import STAGES, totals

INK, FIR, COPPER, IVORY, MUTED = "#201E1B", "#143D32", "#C38B61", "#FCF4EC", "#B6C7BB"


def render(tasks, eta, mobile=False):
    width, height = (560, 250) if mobile else (1200, 250)
    pad = 26 if mobile else 40
    inner = width - 2 * pad
    done, total = totals(tasks)
    percent = 100 * done // total  # Never display 100% before the last weighted task.
    if eta == (0, 0):
        label = "Complete"
    elif eta is None:
        label = "Collecting history"
    elif eta[0] == eta[1]:
        label = f"~{eta[0]} days"
    else:
        label = f"~{eta[0]}–{eta[1]} days"
    description = f"{done} of {total} weighted points completed. ETA: {label}. Web MVP S6."
    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img" aria-labelledby="title description">',
        '<title id="title">Road to the web MVP</title>',
        f'<desc id="description">{escape(description)}</desc>',
        f'<rect width="{width}" height="{height}" rx="5" fill="{INK}"/>',
        f'<rect x="1" y="1" width="{width-2}" height="{height-2}" rx="5" fill="{FIR}"/>',
        f'<g font-family="Arial, Helvetica, sans-serif" fill="{IVORY}">',
        f'<text x="{pad}" y="35" font-size="17" font-weight="700" letter-spacing="2">ROAD TO WEB MVP / S6</text>',
        f'<text x="{pad}" y="99" font-size="55" font-weight="700">{percent}%</text>',
        f'<text x="{pad + 155}" y="94" font-size="17" fill="{MUTED}">{done}/{total} weighted points</text>',
        f'<text x="{width-pad}" y="35" text-anchor="end" font-size="17" fill="{COPPER}">ETA</text>',
        f'<text x="{width-pad}" y="{65 if mobile else 94}" text-anchor="end" font-size="{18 if mobile else 28}" font-weight="700">{escape(label)}</text>',
        f'<rect x="{pad}" y="119" width="{inner}" height="15" rx="2" fill="#31554A"/>',
        f'<rect x="{pad}" y="119" width="{inner*done/total:.2f}" height="15" rx="2" fill="{COPPER}"/>',
    ]
    names = ("Base", "GGUF", "CPU", "ARM", "WASM", "WebGPU", "MVP")
    for index, (stage, name) in enumerate(zip(STAGES, names)):
        left = pad + index * inner / 7
        seg = inner / 7 - 5
        a, b = totals(tasks, stage)
        lines += [
            f'<rect x="{left:.2f}" y="160" width="{seg:.2f}" height="8" fill="#31554A"/>',
            f'<rect x="{left:.2f}" y="160" width="{seg*a/b:.2f}" height="8" fill="{COPPER}"/>',
            f'<text x="{left:.2f}" y="190" font-size="{17 if mobile else 20}" font-weight="700">{stage}</text>',
            f'<text x="{left:.2f}" y="210" font-size="{12 if mobile else 16}" fill="{MUTED}">{name}</text>',
        ]
    lines += [f'<text x="{pad}" y="236" font-size="13" fill="{MUTED}">Weighted backlog · estimate, not a release commitment</text>',
              '</g>', '</svg>']
    return "\n".join(lines) + "\n"
