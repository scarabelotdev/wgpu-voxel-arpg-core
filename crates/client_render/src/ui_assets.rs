//! Assets de UI embarcados na GPU:
//! - Logo ilustrado `VoxelCore — VOXEL REALMS` decodificado de RLE RGBA8 (`assets/ui/logo_VoxelCore.rle`)
//! - Atlas procedural de Ícones Pixel-Art 16x16 (`256x64` = 16x4 slots) para Classes, Ferramentas, Recursos, Inventário e Menus!

pub const ICON_SIZE: u32 = 16;
pub const ATLAS_COLS: u32 = 16;
pub const ATLAS_ROWS: u32 = 4;
pub const ATLAS_W: u32 = ICON_SIZE * ATLAS_COLS;
pub const ATLAS_H: u32 = ICON_SIZE * ATLAS_ROWS;

const LOGO_RLE: &[u8] = include_bytes!("../../../assets/ui/logo_VoxelCore.rle");
const FONT_RLE: &[u8] = include_bytes!("../../../assets/ui/font_atlas.rle");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IconId {
    Sword = 0,
    Bow = 1,
    Staff = 2,
    Orb = 3,
    Pickaxe = 4,
    Shield = 5,
    Potion = 6,
    Relic = 7,
    Wood = 8,
    Stone = 9,
    Copper = 10,
    Iron = 11,
    Aether = 12,
    RunicGold = 13,
    Essence = 14,
    GoldCoin = 15,
    Torch = 16,
    Obsidian = 17,
    GrassBlock = 18,
    SandBlock = 19,
    Heart = 20,
    ManaDrop = 21,
    CompassStar = 22,
    CoopGlobe = 23,
    Gear = 24,
    Sparkle = 25,
    Crown = 26,
    Fox = 27,
}

impl IconId {
    pub fn uv_rect(self) -> [f32; 4] {
        let idx = self as u32;
        let col = idx % ATLAS_COLS;
        let row = idx / ATLAS_COLS;
        let u0 = (col * ICON_SIZE) as f32 / ATLAS_W as f32;
        let v0 = (row * ICON_SIZE) as f32 / ATLAS_H as f32;
        let u1 = ((col + 1) * ICON_SIZE) as f32 / ATLAS_W as f32;
        let v1 = ((row + 1) * ICON_SIZE) as f32 / ATLAS_H as f32;
        [u0, v0, u1, v1]
    }
}

/// Decodifica o logo embarcado (`[u32 w][u32 h]` + runs `[u8 count, r, g, b, a]`).
pub fn decode_logo_rgba() -> (u32, u32, Vec<u8>) {
    decode_rle_rgba(LOGO_RLE)
}

/// Decodifica o Atlas de Fonte GPU anti-aliased (`512x240`, Candara Bold + numerais alinhados).
pub fn decode_font_atlas_rgba() -> (u32, u32, Vec<u8>) {
    decode_rle_rgba(FONT_RLE)
}

fn decode_rle_rgba(data: &[u8]) -> (u32, u32, Vec<u8>) {
    if data.len() < 8 {
        return (1, 1, vec![255, 255, 255, 0]);
    }
    let w = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let h = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    let mut i = 8usize;
    while i + 5 <= data.len() {
        let count = data[i] as usize;
        let px = [data[i + 1], data[i + 2], data[i + 3], data[i + 4]];
        for _ in 0..count {
            out.extend_from_slice(&px);
        }
        i += 5;
    }
    out.resize((w * h * 4) as usize, 0);
    (w, h, out)
}

struct Canvas {
    rgba: Vec<u8>,
}

impl Canvas {
    fn new() -> Self {
        Self {
            rgba: vec![0u8; (ATLAS_W * ATLAS_H * 4) as usize],
        }
    }

    fn set(&mut self, icon: IconId, x: i32, y: i32, c: [u8; 4]) {
        if !(0..16).contains(&x) || !(0..16).contains(&y) {
            return;
        }
        let idx = icon as u32;
        let ox = (idx % ATLAS_COLS) * ICON_SIZE + x as u32;
        let oy = (idx / ATLAS_COLS) * ICON_SIZE + y as u32;
        let off = ((oy * ATLAS_W + ox) * 4) as usize;
        self.rgba[off..off + 4].copy_from_slice(&c);
    }

    fn rect(&mut self, icon: IconId, x: i32, y: i32, w: i32, h: i32, c: [u8; 4]) {
        for yy in y..(y + h) {
            for xx in x..(x + w) {
                self.set(icon, xx, yy, c);
            }
        }
    }

    /// Adiciona contorno escuro sutil de 1px ao redor de pixels opacos para máxima leitura em vidro escuro!
    fn outline(&mut self, icon: IconId) {
        let idx = icon as u32;
        let ox0 = (idx % ATLAS_COLS) * ICON_SIZE;
        let oy0 = (idx / ATLAS_COLS) * ICON_SIZE;
        let mut copy = [[0u8; 4]; 256];
        for y in 0..16u32 {
            for x in 0..16u32 {
                let off = (((oy0 + y) * ATLAS_W + (ox0 + x)) * 4) as usize;
                copy[(y * 16 + x) as usize].copy_from_slice(&self.rgba[off..off + 4]);
            }
        }
        for y in 0..16i32 {
            for x in 0..16i32 {
                if copy[(y * 16 + x) as usize][3] > 20 {
                    continue;
                }
                let mut adj = false;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nx = x + dx;
                    let ny = y + dy;
                    if (0..16).contains(&nx) && (0..16).contains(&ny) {
                        if copy[(ny * 16 + nx) as usize][3] > 180 {
                            adj = true;
                            break;
                        }
                    }
                }
                if adj {
                    self.set(icon, x, y, [14, 12, 20, 215]);
                }
            }
        }
    }
}

/// Constrói o Atlas 256x64 RGBA8 de ícones pixel-art 16x16 com sombreamento e contorno.
pub fn build_icon_atlas_rgba() -> Vec<u8> {
    let mut c = Canvas::new();

    // 0: SWORD (lâmina diagonal prateada + guarda dourada + cabo rubi)
    for i in 0..9 {
        let x = 5 + i;
        let y = 10 - i;
        c.set(IconId::Sword, x, y, [245, 248, 255, 255]);
        c.set(IconId::Sword, x + 1, y, [185, 198, 218, 255]);
        c.set(IconId::Sword, x, y + 1, [205, 218, 236, 255]);
    }
    c.rect(IconId::Sword, 4, 9, 4, 2, [242, 198, 86, 255]);
    c.rect(IconId::Sword, 5, 10, 2, 3, [215, 155, 58, 255]);
    c.set(IconId::Sword, 3, 12, [138, 72, 46, 255]);
    c.set(IconId::Sword, 2, 13, [235, 82, 86, 255]);
    c.outline(IconId::Sword);

    // 1: BOW (arco recurvo de madeira + corda + flecha esmeralda)
    for (x, y) in [(4, 2), (3, 3), (3, 4), (2, 5), (2, 6), (2, 7), (2, 8), (2, 9), (2, 10), (3, 11), (3, 12), (4, 13), (5, 2), (5, 13)] {
        c.set(IconId::Bow, x, y, [188, 122, 66, 255]);
        c.set(IconId::Bow, x + 1, y, [146, 88, 44, 255]);
    }
    for y in 3..13 {
        c.set(IconId::Bow, 6, y, [232, 226, 212, 230]);
    }
    for x in 4..13 {
        c.set(IconId::Bow, x, 8, [238, 206, 124, 255]);
    }
    c.rect(IconId::Bow, 11, 7, 3, 3, [76, 228, 190, 255]);
    c.set(IconId::Bow, 14, 8, [225, 255, 245, 255]);
    c.outline(IconId::Bow);

    // 2: STAFF (cajado diagonal + anel ouro + cristal ciano brilhante)
    for i in 0..9 {
        c.set(IconId::Staff, 3 + i, 12 - i, [156, 102, 58, 255]);
        c.set(IconId::Staff, 4 + i, 12 - i, [118, 72, 38, 255]);
    }
    c.rect(IconId::Staff, 9, 4, 4, 2, [242, 198, 86, 255]);
    c.rect(IconId::Staff, 10, 1, 4, 4, [72, 212, 255, 255]);
    c.rect(IconId::Staff, 11, 2, 2, 2, [225, 252, 255, 255]);
    c.outline(IconId::Staff);

    // 3: ORB (orbe do vazio violeta + anel dourado)
    c.rect(IconId::Orb, 5, 4, 6, 8, [164, 88, 242, 255]);
    c.rect(IconId::Orb, 4, 5, 8, 6, [184, 108, 255, 255]);
    c.rect(IconId::Orb, 6, 5, 3, 3, [238, 212, 255, 255]);
    c.rect(IconId::Orb, 2, 7, 12, 2, [244, 198, 88, 255]);
    c.outline(IconId::Orb);

    // 4: PICKAXE (picareta diagonal metálica brilhante — tintável por tier!)
    for i in 0..9 {
        c.set(IconId::Pickaxe, 2 + i, 13 - i, [166, 112, 64, 255]);
        c.set(IconId::Pickaxe, 3 + i, 13 - i, [126, 80, 44, 255]);
    }
    // Cabeça curvada da picareta (branca/prateada clara pra aceitar tint de cobre/ferro/aether/ouro!)
    for (x, y) in [(5, 2), (6, 2), (7, 2), (8, 2), (9, 3), (10, 3), (11, 4), (12, 5), (12, 6), (13, 7), (13, 8), (13, 9), (12, 10)] {
        c.set(IconId::Pickaxe, x, y, [240, 245, 255, 255]);
        c.set(IconId::Pickaxe, x, y + 1, [186, 198, 218, 255]);
    }
    c.outline(IconId::Pickaxe);

    // 5: SHIELD (escudo heráldico com borda dourada)
    c.rect(IconId::Shield, 3, 2, 10, 8, [238, 194, 86, 255]);
    c.rect(IconId::Shield, 4, 3, 8, 7, [76, 138, 196, 255]);
    c.rect(IconId::Shield, 5, 10, 6, 2, [238, 194, 86, 255]);
    c.rect(IconId::Shield, 6, 12, 4, 2, [238, 194, 86, 255]);
    c.rect(IconId::Shield, 7, 4, 2, 6, [244, 224, 152, 255]);
    c.outline(IconId::Shield);

    // 6: POTION (frasco de vidro arredondado + líquido rubi + rolha + brilho)
    c.rect(IconId::Potion, 6, 2, 4, 2, [176, 118, 68, 255]);
    c.rect(IconId::Potion, 6, 4, 4, 2, [202, 224, 238, 255]);
    c.rect(IconId::Potion, 4, 6, 8, 7, [224, 48, 66, 255]);
    c.rect(IconId::Potion, 3, 7, 10, 5, [238, 56, 74, 255]);
    c.rect(IconId::Potion, 5, 13, 6, 1, [164, 32, 46, 255]);
    c.rect(IconId::Potion, 5, 7, 2, 3, [255, 196, 206, 255]);
    c.outline(IconId::Potion);

    // 7: RELIC (relíquia de Boss obsidiana + núcleo violeta)
    c.rect(IconId::Relic, 5, 2, 6, 12, [54, 42, 76, 255]);
    c.rect(IconId::Relic, 3, 5, 10, 6, [74, 58, 102, 255]);
    c.rect(IconId::Relic, 6, 5, 4, 6, [212, 92, 255, 255]);
    c.rect(IconId::Relic, 7, 6, 2, 4, [255, 222, 255, 255]);
    c.outline(IconId::Relic);

    // 8: WOOD (tora de madeira)
    c.rect(IconId::Wood, 3, 4, 10, 8, [142, 90, 48, 255]);
    c.rect(IconId::Wood, 3, 4, 10, 2, [178, 122, 70, 255]);
    c.rect(IconId::Wood, 4, 7, 8, 1, [106, 66, 34, 255]);
    c.rect(IconId::Wood, 4, 10, 8, 1, [106, 66, 34, 255]);
    c.outline(IconId::Wood);

    // 9: STONE (bloco de pedra esculpido)
    c.rect(IconId::Stone, 3, 3, 10, 10, [146, 152, 162, 255]);
    c.rect(IconId::Stone, 3, 3, 10, 2, [186, 192, 204, 255]);
    c.rect(IconId::Stone, 4, 7, 4, 2, [112, 118, 128, 255]);
    c.rect(IconId::Stone, 9, 9, 3, 2, [112, 118, 128, 255]);
    c.outline(IconId::Stone);

    // 10: COPPER (barra de cobre quente)
    c.rect(IconId::Copper, 3, 6, 10, 6, [216, 124, 66, 255]);
    c.rect(IconId::Copper, 4, 5, 8, 2, [246, 168, 104, 255]);
    c.rect(IconId::Copper, 5, 6, 4, 1, [255, 218, 174, 255]);
    c.outline(IconId::Copper);

    // 11: IRON (barra de ferro brilhante)
    c.rect(IconId::Iron, 3, 6, 10, 6, [182, 192, 208, 255]);
    c.rect(IconId::Iron, 4, 5, 8, 2, [226, 234, 246, 255]);
    c.rect(IconId::Iron, 5, 6, 4, 1, [255, 255, 255, 255]);
    c.outline(IconId::Iron);

    // 12: AETHER (cristal ciano facetado)
    c.rect(IconId::Aether, 6, 2, 4, 12, [68, 214, 248, 255]);
    c.rect(IconId::Aether, 4, 5, 8, 6, [92, 228, 255, 255]);
    c.rect(IconId::Aether, 6, 4, 2, 5, [226, 252, 255, 255]);
    c.outline(IconId::Aether);

    // 13: RUNIC GOLD (barra de ouro rúnico)
    c.rect(IconId::RunicGold, 3, 5, 10, 6, [238, 186, 56, 255]);
    c.rect(IconId::RunicGold, 4, 4, 8, 2, [255, 226, 118, 255]);
    c.rect(IconId::RunicGold, 7, 7, 2, 2, [96, 232, 255, 255]);
    c.outline(IconId::RunicGold);

    // 14: ESSENCE (chama violeta do vazio)
    c.rect(IconId::Essence, 6, 3, 4, 10, [188, 92, 252, 255]);
    c.rect(IconId::Essence, 4, 6, 8, 5, [162, 68, 236, 255]);
    c.rect(IconId::Essence, 7, 6, 2, 4, [246, 212, 255, 255]);
    c.outline(IconId::Essence);

    // 15: GOLD COIN (moeda dourada brilhante)
    c.rect(IconId::GoldCoin, 4, 3, 8, 10, [244, 196, 62, 255]);
    c.rect(IconId::GoldCoin, 3, 4, 10, 8, [244, 196, 62, 255]);
    c.rect(IconId::GoldCoin, 5, 4, 6, 8, [255, 226, 108, 255]);
    c.rect(IconId::GoldCoin, 7, 5, 2, 6, [212, 152, 34, 255]);
    c.outline(IconId::GoldCoin);

    // 16: TORCH
    c.rect(IconId::Torch, 7, 6, 2, 8, [142, 90, 48, 255]);
    c.rect(IconId::Torch, 6, 2, 4, 4, [255, 168, 48, 255]);
    c.rect(IconId::Torch, 7, 3, 2, 2, [255, 246, 178, 255]);
    c.outline(IconId::Torch);

    // 17: OBSIDIAN
    c.rect(IconId::Obsidian, 3, 3, 10, 10, [48, 38, 66, 255]);
    c.rect(IconId::Obsidian, 3, 3, 10, 2, [76, 60, 104, 255]);
    c.rect(IconId::Obsidian, 5, 6, 2, 2, [148, 84, 226, 255]);
    c.rect(IconId::Obsidian, 9, 9, 2, 2, [148, 84, 226, 255]);
    c.outline(IconId::Obsidian);

    // 18: GRASS BLOCK
    c.rect(IconId::GrassBlock, 3, 3, 10, 4, [88, 184, 82, 255]);
    c.rect(IconId::GrassBlock, 3, 7, 10, 6, [138, 96, 62, 255]);
    c.outline(IconId::GrassBlock);

    // 19: SAND BLOCK
    c.rect(IconId::SandBlock, 3, 3, 10, 10, [228, 198, 128, 255]);
    c.rect(IconId::SandBlock, 3, 3, 10, 2, [246, 224, 164, 255]);
    c.outline(IconId::SandBlock);

    // 20: HEART
    c.rect(IconId::Heart, 3, 4, 4, 4, [236, 56, 72, 255]);
    c.rect(IconId::Heart, 9, 4, 4, 4, [236, 56, 72, 255]);
    c.rect(IconId::Heart, 3, 6, 10, 3, [236, 56, 72, 255]);
    c.rect(IconId::Heart, 5, 9, 6, 2, [212, 42, 58, 255]);
    c.rect(IconId::Heart, 7, 11, 2, 2, [186, 32, 48, 255]);
    c.set(IconId::Heart, 4, 5, [255, 192, 202, 255]);
    c.outline(IconId::Heart);

    // 21: MANA DROP
    c.rect(IconId::ManaDrop, 7, 2, 2, 3, [96, 204, 255, 255]);
    c.rect(IconId::ManaDrop, 5, 5, 6, 4, [62, 168, 250, 255]);
    c.rect(IconId::ManaDrop, 4, 8, 8, 4, [48, 144, 236, 255]);
    c.rect(IconId::ManaDrop, 6, 12, 4, 2, [38, 118, 212, 255]);
    c.rect(IconId::ManaDrop, 6, 7, 2, 3, [202, 242, 255, 255]);
    c.outline(IconId::ManaDrop);

    // 22: COMPASS STAR
    c.rect(IconId::CompassStar, 7, 2, 2, 12, [246, 204, 96, 255]);
    c.rect(IconId::CompassStar, 2, 7, 12, 2, [246, 204, 96, 255]);
    c.rect(IconId::CompassStar, 6, 6, 4, 4, [255, 244, 196, 255]);
    c.outline(IconId::CompassStar);

    // 23: CO-OP GLOBE
    c.rect(IconId::CoopGlobe, 4, 3, 8, 10, [54, 164, 224, 255]);
    c.rect(IconId::CoopGlobe, 3, 4, 10, 8, [54, 164, 224, 255]);
    c.rect(IconId::CoopGlobe, 4, 5, 4, 3, [86, 202, 114, 255]);
    c.rect(IconId::CoopGlobe, 8, 8, 4, 3, [86, 202, 114, 255]);
    c.rect(IconId::CoopGlobe, 6, 4, 2, 2, [196, 244, 255, 255]);
    c.outline(IconId::CoopGlobe);

    // 24: GEAR (Settings)
    c.rect(IconId::Gear, 6, 2, 4, 12, [206, 212, 224, 255]);
    c.rect(IconId::Gear, 2, 6, 12, 4, [206, 212, 224, 255]);
    c.rect(IconId::Gear, 4, 4, 8, 8, [224, 228, 238, 255]);
    c.rect(IconId::Gear, 6, 6, 4, 4, [28, 30, 42, 255]);
    c.outline(IconId::Gear);

    // 25: SPARKLE
    c.rect(IconId::Sparkle, 7, 2, 2, 12, [255, 226, 116, 255]);
    c.rect(IconId::Sparkle, 2, 7, 12, 2, [255, 226, 116, 255]);
    c.rect(IconId::Sparkle, 6, 6, 4, 4, [255, 252, 228, 255]);
    c.outline(IconId::Sparkle);

    // 26: CROWN
    c.rect(IconId::Crown, 2, 9, 12, 4, [244, 194, 66, 255]);
    c.rect(IconId::Crown, 2, 5, 2, 4, [244, 194, 66, 255]);
    c.rect(IconId::Crown, 7, 4, 2, 5, [255, 222, 102, 255]);
    c.rect(IconId::Crown, 12, 5, 2, 4, [244, 194, 66, 255]);
    c.rect(IconId::Crown, 7, 10, 2, 2, [82, 228, 255, 255]);
    c.outline(IconId::Crown);

    // 27: FOX
    c.rect(IconId::Fox, 4, 5, 8, 7, [238, 124, 52, 255]);
    c.rect(IconId::Fox, 3, 3, 2, 3, [238, 124, 52, 255]);
    c.rect(IconId::Fox, 11, 3, 2, 3, [238, 124, 52, 255]);
    c.rect(IconId::Fox, 6, 9, 4, 3, [250, 244, 232, 255]);
    c.set(IconId::Fox, 5, 7, [24, 22, 30, 255]);
    c.set(IconId::Fox, 10, 7, [24, 22, 30, 255]);
    c.outline(IconId::Fox);

    c.rgba
}
