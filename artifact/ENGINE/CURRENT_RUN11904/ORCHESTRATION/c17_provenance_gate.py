import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'C17_PROVENANCE_NEGATIVE_CONTROL_V1.yaml').read_text(encoding='utf-8'))
def gate(method,record):
 spec=D['methods'].get(method)
 if not spec:return {'status':'BLOCKED_UNKNOWN_METHOD'}
 missing=[k for k in spec['required'] if not record.get(k)]
 return {'status':'BLOCKED_PROVENANCE' if missing else 'PROVENANCE_READY','missing':missing,'claim_ceiling':D['claim_ceiling']}
