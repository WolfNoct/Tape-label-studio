// Regenerate the embedded UI font with opentype.js 1.3.4.
// node assets/build-volser-font.cjs IBMPlexMono-Medium.ttf path/to/opentype.js OFL.txt
// Source: https://github.com/google/fonts/tree/main/ofl/ibmplexmono
const fs = require('node:fs');
const path = require('node:path');

const [sourceFile, parserFile, licenseFile] = process.argv.slice(2);
const opentype = require(path.resolve(parserFile));
const source = opentype.loadSync(sourceFile);
const license = fs.readFileSync(licenseFile, 'utf8');
const unitsPerEm = 1000;
const ascender = 1060;
const descender = -440;
const scale = 0.9 * unitsPerEm / source.unitsPerEm;

function centeredGlyph(original, unicode) {
    const box = original.getBoundingBox();
    const offsetX = (unitsPerEm - (box.x1 + box.x2) * scale) / 2;
    const outline = new opentype.Path();
    outline.commands = original.path.commands.map((command) => {
        const scaled = { type: command.type };
        for (const key of ['x', 'y', 'x1', 'y1', 'x2', 'y2']) {
            if (key in command) {
                scaled[key] = Math.round(command[key] * scale + (key[0] === 'x' ? offsetX : 0));
            }
        }
        return scaled;
    });
    return new opentype.Glyph({
        name: original.name,
        unicode,
        advanceWidth: unitsPerEm,
        path: outline,
    });
}

const glyphs = [centeredGlyph(source.glyphs.get(0))];
for (const [start, end] of [[0x20, 0x7e], [0xa0, 0xff], [0x400, 0x4ff]]) {
    for (let code = start; code <= end; code++) {
        const character = String.fromCodePoint(code);
        if (source.hasChar(character)) {
            glyphs.push(centeredGlyph(source.charToGlyph(character), code));
        }
    }
}

const font = new opentype.Font({
    familyName: 'Tape Label VOLSER',
    styleName: 'Regular',
    unitsPerEm,
    ascender,
    descender,
    copyright: source.names.copyright.en,
    license,
    licenseURL: 'https://openfontlicense.org/open-font-license-official-text/',
    glyphs,
});

function checksum(table) {
    const padded = Buffer.alloc(Math.ceil(table.length / 4) * 4);
    table.copy(padded);
    let sum = 0;
    for (let offset = 0; offset < padded.length; offset += 4) {
        sum = (sum + padded.readUInt32BE(offset)) >>> 0;
    }
    return sum;
}

const bytes = Buffer.from(font.toArrayBuffer());
const records = new Map();
for (let index = 0; index < bytes.readUInt16BE(4); index++) {
    const record = 12 + 16 * index;
    records.set(bytes.toString('ascii', record, record + 4), {
        record,
        offset: bytes.readUInt32BE(record + 8),
        length: bytes.readUInt32BE(record + 12),
    });
}
// Match the Windows line metrics to the typographic metrics and update sfnt checksums.
const os2 = records.get('OS/2');
bytes.writeUInt16BE(ascender, os2.offset + 74);
bytes.writeUInt16BE(-descender, os2.offset + 76);
bytes.writeUInt32BE(checksum(bytes.subarray(os2.offset, os2.offset + os2.length)), os2.record + 4);
const head = records.get('head');
bytes.writeUInt32BE(0, head.offset + 8);
bytes.writeUInt32BE((0xb1b0afba - checksum(bytes)) >>> 0, head.offset + 8);
fs.writeFileSync(path.join(__dirname, 'volser-mono.otf'), bytes);
