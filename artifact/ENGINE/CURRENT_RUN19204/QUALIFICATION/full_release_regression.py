def qualify(root_suite=True,special_4304=True,special_4354=True,static=True,clean_env=True):
 gates={'root_suite':root_suite,'special_4304':special_4304,'special_4354':special_4354,'static':static,'clean_env':clean_env}
 failed=[k for k,v in gates.items() if not v]
 return {'status':'FULL_RELEASE_REGRESSION_READY' if not failed else 'FULL_RELEASE_REGRESSION_FAIL','failed':failed}
def runner_contracts():return {'root':'EXCLUDE_SPECIAL_RELATIVE_IMPORT_SUITES','4304':'RUN_FROM_OWN_VALIDATION_CWD','4354':'RUN_FROM_OWN_VALIDATION_CWD'}
