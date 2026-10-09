import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'C18_ADVERSARIAL_FIXTURES_V1.yaml').read_text(encoding='utf-8'))
IDX={x['id']:x for x in D['fixtures']}
def expected(fixture_id): return IDX[fixture_id]['expected']
def pass_fixture(fixture_id,actual): return actual==expected(fixture_id)
