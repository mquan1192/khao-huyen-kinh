
def tayson_state(): return {'span':'1789-1801','source':'A1237_CORRECTED_PROFILE','qing_identity':'NOT_ESTABLISHED','relationship':'LEAP_MONTH_SIMILARITY_WITH_NEW_MOON_DIFFERENCES'}
def can_claim_exact_shixian(): return False
def compare_identity(leap_month_match:bool,new_moon_match:bool):
 return 'OUTPUT_SIMILARITY_ONLY' if leap_month_match and not new_moon_match else ('IDENTITY_NOT_PROVEN' if leap_month_match and new_moon_match else 'DIVERGENCE_PRESENT')
