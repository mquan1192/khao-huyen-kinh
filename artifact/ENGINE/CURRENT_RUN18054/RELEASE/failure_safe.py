POLICY={'optional_source':'CAPABILITY_DISABLED','optional_module':'MODULE_DISABLED','mandatory_registry':'BOOT_BLOCKED','corrupt_registry':'BOOT_INTEGRITY_FAIL','incompatible_profile':'PROFILE_REJECTED','partial_extraction':'PARTIAL_INPUT_REJECTED'}
def handle(kind,fallback=None):
 status=POLICY.get(kind,'UNKNOWN_DEPENDENCY_BLOCKED')
 if fallback not in (None,False): return {'status':'UNSAFE_FALLBACK_BLOCKED','requested_fallback':fallback}
 return {'status':status,'fallback_used':False}
def can_silently_fallback():return False
