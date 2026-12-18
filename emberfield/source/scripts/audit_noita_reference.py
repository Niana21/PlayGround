#!/usr/bin/env python3
"""Source-structure audit, NOT a Noita simulator or a gameplay test.

Consumes only pinned, user-authorized references. Never imports their code,
executes Lua, opens a game process, or puts raw game data in our assets.
The cache is disposable. --fetch re-downloads the exact pinned URLs, verifies
SHA256, and saves only to the explicit research cache. No API credentials.
Python standard library only. Run from any working directory.
"""
import argparse
from pathlib import Path
import hashlib
import json
import re
import struct
import xml.etree.ElementTree as ET
from collections import Counter
from urllib.request import Request, urlopen

R = Path(__file__).resolve().parents[1]
A = R / 'artifacts/research-noita'
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--cache', type=Path, default=R.parent / '.cache/noita-audit')
p.add_argument('--fetch', action='store_true')
p.add_argument('--verify-release72', action='store_true', help='Study-stage proof: shipped 72 production inputs and APK were not changed.')
a = p.parse_args()
ledger = json.loads((A / 'pinned-files.json').read_text())
checks = []

def check(name, ok, detail=None):
    record = {'id': name, 'pass': bool(ok)}
    if detail is not None:
        record['observed'] = detail
    checks.append(record)
    if not ok:
        raise AssertionError(name + ': ' + repr(detail))

def digest(b):
    return hashlib.sha256(b).hexdigest()

def file(n):
    return a.cache / n

def text(n):
    return file(n).read_text()

def xml(n):
    return ET.parse(file('data/' + n)).getroot()

def png_size(n):
    b = file('data/' + n).read_bytes()
    assert b[:8] == b'\x89PNG\r\n\x1a\n' and b[12:16] == b'IHDR'
    return struct.unpack('>II', b[16:24])

try:
    for f in ledger['files']:
        target = file(f['cache_path'])
        if a.fetch and not target.is_file():
            # Ledger is our own fixed allowlist, not URLs taken from a web page's instructions.
            assert f['url'].startswith('https://raw.githubusercontent.com/')
            assert '/main/' not in f['url'] and '/master/' not in f['url']
            with urlopen(Request(f['url'], headers={'User-Agent': 'Emberfield-source-audit'}), timeout=40) as response:
                data = response.read(3_000_001)
            assert len(data) <= 3_000_000 and digest(data) == f['sha256']
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        data = target.read_bytes()
        check('source-sha256:' + f['cache_path'], len(data) == f['bytes'] and digest(data) == f['sha256'])

    mats = xml('materials.xml')
    nodes = [m for m in mats if m.tag in ('CellData', 'CellDataChild')]
    counts = Counter(m.get('name') for m in nodes)
    check('material-declarations-are-not-unique-names', len(nodes) == 468 and len(counts) == 466, {'declarations': len(nodes), 'unique_names': len(counts)})
    check('duplicate-name-counterexample', {k: v for k, v in counts.items() if v > 1} == {'rock_box2d': 2, 'meat_pumpkin': 2})
    check('base-child-load-order-must-be-preserved', Counter(m.tag for m in nodes) == {'CellData': 224, 'CellDataChild': 244})
    reactions = [m for m in mats if m.tag in ('Reaction', 'ReqReaction')]
    check('raw-reactions-are-not-expanded-reactions', len(reactions) == 330 and sum(m.tag == 'ReqReaction' for m in reactions) == 5)
    # Unique selected names only; this lookup is NOT an engine-compatible id allocator.
    def mat(name):
        found = [m for m in nodes if m.get('name') == name]
        assert len(found) == 1
        return found[0]
    check('graphics-colour-is-not-wang-material-code', mat('water').get('wang_color') != mat('water').find('Graphics').get('color'))
    check('raw-density-order-water-above-oil', float(mat('water').get('density')) > float(mat('oil').get('density')))
    check('liquid-cell-type-does-not-imply-flowing-liquid', mat('rock_static').get('cell_type') == 'liquid' and mat('rock_static').get('liquid_static') == '1')
    check('child-omits-inherited-physical-properties', mat('rock_static_wet').get('_parent') == 'rock_static' and mat('rock_static_wet').get('density') is None)
    check('water-freeze-melt-links', mat('water').get('cold_freezes_to_material') == 'ice_static' and mat('water').get('warmth_melts_to_material') == 'steam')
    detox = [q for q in reactions if q.get('input_cell1') == 'water' and q.get('input_cell2') == 'radioactive_liquid']
    check('water-toxic-liquid-is-material-transformation', any(q.get('output_cell1') == 'water' and q.get('output_cell2') == 'water' for q in detox))
    lava = [q for q in reactions if q.get('input_cell1') == '[lava]' and q.get('input_cell2') == 'water']
    check('lava-water-is-solid-plus-gas', any(q.get('output_cell1') == 'rock_static' and q.get('output_cell2') == 'steam' for q in lava))
    check('reaction-probability-unit-conversion-in-parser', 'r.probability.unwrap_or(100.0) * 100.0' in text('vitaminmoo/crates/noita-materials/src/db.rs'))
    check('real-install-upstream-tests-can-skip', 'let Some(db) = open_or_skip() else { return };' in text('vitaminmoo/crates/noita-materials/tests/real_install.rs'))

    player = xml('enemies_gfx/player.xml')
    anims = {x.get('name'): x for x in player.findall('RectAnimation')}
    check('player-54-declared-not-necessarily-active-animations', len(anims) == 54)
    check('player-45-declared-frame-events', sum(len(x.findall('Event')) for x in anims.values()) == 45)
    check('sprite-metadata-distinct-states', set(('stand', 'walk', 'walk_backwards', 'jump_up', 'jump_fall', 'land', 'swim_idle', 'swim_move', 'fly_idle', 'fly_move', 'hurt', 'kick', 'throw')).issubset(anims))
    check('sprite-seconds-not-all-values-are-frames', anims['walk'].get('frame_wait') == '0.105')
    check('nonlooping-landing-state', anims['land'].get('loop') == '0' and anims['land'].get('frame_count') == '3')
    check('frame-footstep-events', [int(x.get('frame')) for x in anims['walk'].findall('Event') if x.get('name') == 'step'] == [0, 3])
    check('per-sprite-attachment-anchors', set(x.get('name') for x in player.findall('Hotspot')) >= {'hand', 'right_arm_start', 'belt', 'cape'})
    shotgun = xml('enemies_gfx/shotgunner.xml')
    ranged = next(c for c in shotgun.findall('RectAnimation') if c.get('name') == 'attack_ranged')
    check('ranged-action-has-delayed-event', any(x.get('name') == 'shoot_bullet' and x.get('frame') == '4' for x in ranged.findall('Event')))
    check('entity-has-independent-hitbox-component', xml('entities/animals/shotgunner.xml').find('HitboxComponent').get('damage_multiplier') == '2.5')
    check('entity-inheritance-is-not-file-local-values', xml('entities/player.xml').find('Base').get('file') == 'data/entities/player_base.xml')
    check('physical-shape-not-visual-line-segment', xml('entities/base_item_physics2.xml').find('PhysicsImageShapeComponent') is not None)
    barrel = xml('entities/props/physics_barrel_oil.xml')
    check('physical-container-leaks-and-spills', barrel.find('MaterialInventoryComponent').get('on_death_spill') == '1' and barrel.find('MaterialInventoryComponent').get('leak_on_damage_percent') == '0.5')

    registry = xml('biome/_biomes_all.xml')
    check('macro-biome-map-distinct-from-material-map', registry.get('biome_image_map') == 'data/biome_impl/biome_map.png' and registry.get('biome_offset_y') == '14')
    check('biome-map-snapshot-dimensions-not-old-example', png_size('biome_impl/biome_map.png') == (70, 48))
    biome_data = {}
    for name in ('coalmine', 'excavationsite', 'snowcave', 'snowcastle', 'rainforest', 'crypt'):
        root = xml('biome/' + name + '.xml')
        topology = root.find('Topology')
        check('biome-three-distinct-inputs:' + name, all(topology.get(k) for k in ('wang_template_file', 'lua_script', 'background_image')))
        biome_data[name] = [m.get('material_name') for m in root.find('Materials').findall('MaterialComponent')]
    check('same-material-set-does-not-mean-same-biome', biome_data['snowcave'] == biome_data['snowcastle'] and png_size('wang_tiles/snowcave.png') != png_size('wang_tiles/snowcastle.png'))
    try:
        xml('biome/vault.xml')
        strict_vault_failed = False
    except ET.ParseError:
        strict_vault_failed = True
    check('preserved-malformed-vault-xml-counterexample', strict_vault_failed and text('data/biome/vault.xml').count('limit_background_image=') == 2)
    mods = text('data/scripts/biome_modifiers.lua')
    check('modifiers-not-just-flat-seed-probability', 'ctx.deaths < 8' in mods and 'ctx.should_be_fully_deterministic == false' in mods)
    check('modifier-random-chance-separated-from-weight', 'CHANCE_OF_MODIFIER_COALMINE = 0.2' in mods and 'probability=0.7' in mods)
    shift = text('data/scripts/magic/fungal_shift.lua')
    check('fungal-shift-has-world-state-and-cooldown', '60*60*5' in shift and 'iter >= 20' in shift and 'ConvertMaterialEverywhere' in shift)
    shader = text('data/shaders/post_final.frag')
    check('postprocessing-has-separated-render-inputs', all(s in shader for s in ('tex_bg', 'tex_fg', 'tex_lights', 'tex_skylight', 'tex_glow', 'tex_fog')))
    check('liquid-refraction-rechecks-displaced-mask', 'extra_data_at_liquid_offset' in shader and 'liquid_distortion_offset *=' in shader)
    check('old-grid-reversing-is-partial-not-an-engine', 'unknown' in text('Hedede/grid/Cell.h') and 'field_' in text('Hedede/grid/WorldChunk.h'))
    check('rng-upstream-states-test-provenance-not-our-live-proof', '2026-08-03' in text('vitaminmoo/crates/noita-rng/tests/game_accuracy.rs'))
    for n, same in [('biome/coalmine.xml', True), ('enemies_gfx/player.xml', True), ('materials.xml', False)]:
        check('cross-mirror-bytes:' + n, (file('vexx32/' + n).read_bytes() == file('data/' + n).read_bytes()) == same)

    production_count = None
    if a.verify_release72:
        pins = json.loads((R / 'artifacts/v72/compiled-inputs.json').read_text())
        for n, h in pins.items():
            check('unchanged72:' + n, digest((R / n).read_bytes()) == h)
        production_count = len(pins)
        delivery = json.loads((R / 'artifacts/v72/delivery.json').read_text())
        check('shipped72-apk-unchanged', digest((R.parent / delivery['apk_file']).read_bytes()) == delivery['apk_sha256'])
        check('shipped72-source-apk-archive-unchanged', digest((R.parent / delivery['bundle_file']).read_bytes()) == delivery['bundle_sha256'])

    report = dict(status='PASS_SOURCE_STRUCTURE_ONLY', checked_date='2026-12-07', source_file_hashes=len(ledger['files']), source_structure_checks=sum(not x['id'].startswith(('source-sha256:', 'unchanged72:', 'shipped72-')) for x in checks), unchanged_production_pins=production_count, checks=checks, gameplay_changes=0, noita_live_game_run=False, upstream_test_suite_run=False, full_original_engine_parity_proven=False, all_source_lines_reviewed=False, android_physical_tested=False)
except Exception as e:
    report = dict(status='FAIL_SOURCE_AUDIT', checks=checks, error=str(e))
    (A / 'source-structure-checks.json').write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n')
    raise
(A / 'source-structure-checks.json').write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n')
print(report['status'], 'pinned files', report['source_file_hashes'], 'source structure checks', report['source_structure_checks'], 'unchanged production pins', production_count)
