ALLOWED={'MAIN_DOOR','BEDROOM','BED','KITCHEN','DESK','ALTAR','LIVING','OTHER'}
def validate(payload):
 missing=[k for k in ('sitting_bearing','facing_bearing') if payload.get(k) is None]
 errors=[]
 for z in payload.get('zones',[]):
  if z.get('zone_type') not in ALLOWED: errors.append('unsupported_zone_type')
  if z.get('bearing') is None: errors.append('zone_bearing_missing')
 return {'state':'READY' if not missing and not errors else 'BLOCKED_INPUT','missing':missing,'errors':errors}
