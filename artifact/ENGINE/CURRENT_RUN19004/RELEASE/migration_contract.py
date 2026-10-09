def migrate(source_run,target_version='0.9.0-rc1'):
 if source_run!=17654:return {'status':'UNSUPPORTED_SOURCE_LINEAGE'}
 return {'status':'SIDE_BY_SIDE_UPGRADE_SUPPORTED','in_place':False,'target':target_version,'historical_state_rewritten':False,'profile_normalization':False}
def rollback_strategy():return 'RESTORE_IMMUTABLE_PREVIOUS_PACKAGE'
