import pathlib,yaml
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'J2_PERSON_SITE_SOURCE_PROFILE.yaml').read_text())
def test_named_profile(): assert D['profile']=='XJBF_VOL33_PERSON_SITE_COMPAT_J2'
def test_marriage_shortcut_excluded(): assert '男女合婚_SHORTCUT' in D['explicit_exclusions']
def test_site_actions(): assert {'修造動土','安牀','入宅'}.issubset(set(D['scope']['site_actions']))
def test_opening_generic_only(): assert '開市' in D['scope']['generic_only_actions']
def test_no_empirical_claim(): assert any('No empirical' in x for x in D['limitations'])
