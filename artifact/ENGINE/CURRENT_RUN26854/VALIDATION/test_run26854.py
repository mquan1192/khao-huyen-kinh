import pathlib,yaml
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'J1_VERIFIED_HOUR_TABLE_SUBSET.yaml').read_text())
def test_four_complete_days(): assert len(D['days'])==4
def test_jiazi_zi(): assert D['days']['甲子']['cells']['子']==['日建','金匱']
def test_yichou_shen(): assert D['days']['乙丑']['cells']['申']==['天乙貴人','天官貴人','司命']
def test_gengshen_yin_has_break(): assert '日破' in D['days']['庚申']['cells']['寅']
def test_xinyou_you_has_five(): assert '五不遇' in D['days']['辛酉']['cells']['酉']
