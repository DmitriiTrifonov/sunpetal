import os, sys, tempfile, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build

A = 'obj1_32x8_62f13d9cc3070d65_97c39ef519088427'
B = 'obj0_16x32_6de723dc62993841_79293d0442e1282e@digits.rubik'
L = 'obj0_64x32_113e4a94c65ae0e3_a0be8bf7745dbaf7@labels.philosopher'


def put(d, name, text):
    p = os.path.join(d, name)
    open(p, 'w', encoding='utf-8').write(text)
    return p


class T(unittest.TestCase):
    def mk(self, ui_rows=build.UI_ROWS):
        d = tempfile.mkdtemp()
        pack = put(d, 'pack.toml', '[p_a]\nkeys = ["%s"]\n\n[p_b]\nkeys = ["%s"]\n\n[p_l]\nkeys = ["%s"]\n' % (A, B, L))
        os.mkdir(os.path.join(d, 'export'))
        put(d, 'export/maps.tsv', 'ds_area\tds_catalog\tds_model\tps2_model\tstatus\tps2_rooms\n'
            'A00\tModel/Area/A00/A00_00.nsbmd\tbg_room\tf1940d2707\tswap\tR00#0\n')
        extra = put(d, 'extra.tsv', 'id\tsize\tfirst\n4a5bf645c6\t1\tdata/EFFECT.BIN@0x21c000\n')
        lines = ['# comment', 'row\tid\tstatus\tkey_prefixes\tnote']
        lines += ['%d\tui.r%d\toriginal\t%s\tx' % (n, n, '62f13d9c;deadbeef' if n == 1 else '') for n in range(1, ui_rows + 1)]
        ui = put(d, 'ui.tsv', '\n'.join(lines) + '\n')
        return pack, os.path.join(d, 'export'), extra, ui

    def test_every_source_gives_its_rows_with_unique_ids(self):
        pack, export, extra, ui = self.mk()
        rows, counts = build.build([pack], export, extra, ui)
        by = {r['id']: r for r in rows}
        self.assertEqual(len(rows), 3 + 1 + 1 + build.UI_ROWS)
        self.assertEqual(by['p_l']['kind'], 'label')
        self.assertEqual((by['p_b']['kind'], by['p_b']['variants']), ('pic2d', 'digits.rubik'))
        self.assertEqual(by['map.A00']['keys'], 'BMD0:Model/Area/A00/A00_00.nsbmd:bg_room')
        self.assertEqual(by['map.A00']['source'], 'ps2:f1940d2707')
        self.assertEqual(by['ps2.4a5bf645c6']['kind'], 'model')
        # the 8e.1 row finds its key in the pack by the prefix and names the one that is not there
        self.assertEqual(by['ui.r1']['keys'], A)
        self.assertIn('нет в пакете: deadbeef', by['ui.r1']['note'])

    def test_a_lost_8e1_row_and_a_repeated_id_stop_the_build(self):
        pack, export, extra, ui = self.mk(ui_rows=build.UI_ROWS - 1)
        with self.assertRaises(SystemExit):
            build.build([pack], export, extra, ui)
        pack, export, extra, ui = self.mk()
        with self.assertRaises(SystemExit):
            build.build([pack, pack], export, extra, ui)

    def test_a_missing_source_is_left_out(self):
        pack, export, extra, ui = self.mk()
        rows, counts = build.build([pack + '.none'], export, None, ui)
        self.assertEqual(len(rows), 1 + build.UI_ROWS)
        self.assertEqual(rows[-1]['keys'], '')

    def test_a_shared_texture_key_has_one_owner(self):
        k1, k2, k3 = (1, 2, 5, 64, 64), (3, 4, 5, 64, 64), (5, 6, 3, 32, 32)
        rows = build.from_textures([
            (k1, 'Model/Area/A46/A46_00.nsbmd.z', 'bg_402r_001'), (k2, 'Model/Area/A46/A46_00.nsbmd.z', 'bg_402r_001'),
            (k1, 'Model/Area/A00/A00_00.nsbmd', 'bg_402r_001'), (k3, 'Model/Item/I15.nsbmd', 'gun'),
            (k1, 'Model/Area/A47/A47_00.nsbmd.z', 'bg_402r2_001')])
        by = {r['id']: r for r in rows}
        self.assertEqual(sorted(by), ['tex.A00_00.bg_402r_001', 'tex.A46_00.bg_402r_001', 'tex.I15.gun'])
        self.assertEqual(by['tex.A00_00.bg_402r_001']['keys'], '64x64_5_0000000000000001_0000000000000002')
        self.assertEqual(by['tex.A00_00.bg_402r_001']['note'], 'также A46_00.bg_402r_001, A47_00.bg_402r2_001')
        self.assertEqual(by['tex.A46_00.bg_402r_001']['keys'], '64x64_5_0000000000000003_0000000000000004')
        build.check(rows, len(rows), None)

    def test_ui_8e1_catalog_has_ps2_sources_for_case_and_menus(self):
        real_ui = os.path.join(build.ROOT, 'data', 'catalog', 'ui_8e1.tsv')
        rows = build.from_ui(real_ui, set())
        build.check(rows, len(rows), rows)
        by = {r['id']: r for r in rows}
        self.assertEqual(by['ui.goods.list']['source'], 'ps2:NAKA#15')
        self.assertEqual(by['ui.case.splash']['source'], 'ps2:NAKA#16')
        self.assertEqual(by['ui.walk.icons']['source'], 'ps2:NAKA#19')
        self.assertEqual(by['ui.title']['source'], 'ps2:YOSHI')
        self.assertEqual(by['ui.guide.page']['source'], 'ds')
        ps2_rows = [r for r in rows if r['source'].startswith('ps2:')]
        self.assertGreaterEqual(len(ps2_rows), 10)


if __name__ == '__main__':
    unittest.main()
