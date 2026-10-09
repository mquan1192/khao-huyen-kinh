
REQUIRED=('year','month_number','leap_flag','month_size','month_start_ganzhi')
def evaluate(rows,expected_months):
 if not rows: return {'ready':False,'reason':'NO_MACHINE_ROWS','coverage':0.0}
 complete=[r for r in rows if all(k in r and r[k] is not None for k in REQUIRED)]
 cov=len(complete)/expected_months if expected_months else 0.0
 return {'ready':len(complete)==expected_months,'reason':'PASS' if len(complete)==expected_months else 'INCOMPLETE_OR_UNVERIFIED','coverage':cov}
def witness_span_is_coverage(): return False
