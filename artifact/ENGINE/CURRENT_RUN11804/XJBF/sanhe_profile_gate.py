import yaml,pathlib
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'XJBF_SANHE_MONTH12_PROFILE_SPLIT_V1.yaml'
D=yaml.safe_load(P.read_text(encoding='utf-8'))
def month12(profile=None):
    if profile=='TRANSMITTED_TABLE': return D['transmitted_table_profile'][12]
    if profile=='PRINCIPLE_DERIVED_TRIAD': return D['principle_derived_profile'][12]
    return {'status':'BLOCKED_PROFILE_REQUIRED','allowed_profiles':['TRANSMITTED_TABLE','PRINCIPLE_DERIVED_TRIAD']}
