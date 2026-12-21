# NEXUS OS out-of-tree package makefile inclusions
include $(sort $(wildcard $(BR2_EXTERNAL_NEXUS_OS_PATH)/package/*/*.mk))
