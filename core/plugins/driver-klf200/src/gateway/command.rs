use std::fmt;

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
#[error("unknown command code {0:#06x}")]
pub struct UnknownCommand(pub u16);

/// Declares the command table of appendix 4, keeping each command's code and
/// its name in the specification on one line.
macro_rules! commands {
    ($($variant:ident = $code:literal, $spec:literal;)*) => {
        /// A gateway command code.
        ///
        /// Variants are named after the specification's own commands, so
        /// several repeat the word the enum is called.
        #[allow(clippy::enum_variant_names, reason = "the names are the specification's")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(u16)]
        pub enum Command {
            $($variant = $code,)*
        }

        impl Command {
            /// The name the specification gives this command.
            pub fn spec_name(self) -> &'static str {
                match self {
                    $(Self::$variant => $spec,)*
                }
            }
        }

        impl TryFrom<u16> for Command {
            type Error = UnknownCommand;

            fn try_from(code: u16) -> Result<Self, Self::Error> {
                match code {
                    $($code => Ok(Self::$variant),)*
                    code => Err(UnknownCommand(code)),
                }
            }
        }
    };
}

impl Command {
    /// The code carried on the wire.
    pub fn code(self) -> u16 {
        self as u16
    }
}

/// Printed as the specification names it, so logs read against the document.
impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.spec_name())
    }
}

commands! {
    ErrorNtf                           = 0x0000, "GW_ERROR_NTF";
    RebootReq                          = 0x0001, "GW_REBOOT_REQ";
    RebootCfm                          = 0x0002, "GW_REBOOT_CFM";
    SetFactoryDefaultReq               = 0x0003, "GW_SET_FACTORY_DEFAULT_REQ";
    SetFactoryDefaultCfm               = 0x0004, "GW_SET_FACTORY_DEFAULT_CFM";
    GetVersionReq                      = 0x0008, "GW_GET_VERSION_REQ";
    GetVersionCfm                      = 0x0009, "GW_GET_VERSION_CFM";
    GetProtocolVersionReq              = 0x000a, "GW_GET_PROTOCOL_VERSION_REQ";
    GetProtocolVersionCfm              = 0x000b, "GW_GET_PROTOCOL_VERSION_CFM";
    GetStateReq                        = 0x000c, "GW_GET_STATE_REQ";
    GetStateCfm                        = 0x000d, "GW_GET_STATE_CFM";
    LeaveLearnStateReq                 = 0x000e, "GW_LEAVE_LEARN_STATE_REQ";
    LeaveLearnStateCfm                 = 0x000f, "GW_LEAVE_LEARN_STATE_CFM";
    GetNetworkSetupReq                 = 0x00e0, "GW_GET_NETWORK_SETUP_REQ";
    GetNetworkSetupCfm                 = 0x00e1, "GW_GET_NETWORK_SETUP_CFM";
    SetNetworkSetupReq                 = 0x00e2, "GW_SET_NETWORK_SETUP_REQ";
    SetNetworkSetupCfm                 = 0x00e3, "GW_SET_NETWORK_SETUP_CFM";
    CsGetSystemtableDataReq            = 0x0100, "GW_CS_GET_SYSTEMTABLE_DATA_REQ";
    CsGetSystemtableDataCfm            = 0x0101, "GW_CS_GET_SYSTEMTABLE_DATA_CFM";
    CsGetSystemtableDataNtf            = 0x0102, "GW_CS_GET_SYSTEMTABLE_DATA_NTF";
    CsDiscoverNodesReq                 = 0x0103, "GW_CS_DISCOVER_NODES_REQ";
    CsDiscoverNodesCfm                 = 0x0104, "GW_CS_DISCOVER_NODES_CFM";
    CsDiscoverNodesNtf                 = 0x0105, "GW_CS_DISCOVER_NODES_NTF";
    CsRemoveNodesReq                   = 0x0106, "GW_CS_REMOVE_NODES_REQ";
    CsRemoveNodesCfm                   = 0x0107, "GW_CS_REMOVE_NODES_CFM";
    CsVirginStateReq                   = 0x0108, "GW_CS_VIRGIN_STATE_REQ";
    CsVirginStateCfm                   = 0x0109, "GW_CS_VIRGIN_STATE_CFM";
    CsControllerCopyReq                = 0x010a, "GW_CS_CONTROLLER_COPY_REQ";
    CsControllerCopyCfm                = 0x010b, "GW_CS_CONTROLLER_COPY_CFM";
    CsControllerCopyNtf                = 0x010c, "GW_CS_CONTROLLER_COPY_NTF";
    CsControllerCopyCancelNtf          = 0x010d, "GW_CS_CONTROLLER_COPY_CANCEL_NTF";
    CsReceiveKeyReq                    = 0x010e, "GW_CS_RECEIVE_KEY_REQ";
    CsReceiveKeyCfm                    = 0x010f, "GW_CS_RECEIVE_KEY_CFM";
    CsReceiveKeyNtf                    = 0x0110, "GW_CS_RECEIVE_KEY_NTF";
    CsPgcJobNtf                        = 0x0111, "GW_CS_PGC_JOB_NTF";
    CsSystemTableUpdateNtf             = 0x0112, "GW_CS_SYSTEM_TABLE_UPDATE_NTF";
    CsGenerateNewKeyReq                = 0x0113, "GW_CS_GENERATE_NEW_KEY_REQ";
    CsGenerateNewKeyCfm                = 0x0114, "GW_CS_GENERATE_NEW_KEY_CFM";
    CsGenerateNewKeyNtf                = 0x0115, "GW_CS_GENERATE_NEW_KEY_NTF";
    CsRepairKeyReq                     = 0x0116, "GW_CS_REPAIR_KEY_REQ";
    CsRepairKeyCfm                     = 0x0117, "GW_CS_REPAIR_KEY_CFM";
    CsRepairKeyNtf                     = 0x0118, "GW_CS_REPAIR_KEY_NTF";
    CsActivateConfigurationModeReq     = 0x0119, "GW_CS_ACTIVATE_CONFIGURATION_MODE_REQ";
    CsActivateConfigurationModeCfm     = 0x011a, "GW_CS_ACTIVATE_CONFIGURATION_MODE_CFM";
    GetNodeInformationReq              = 0x0200, "GW_GET_NODE_INFORMATION_REQ";
    GetNodeInformationCfm              = 0x0201, "GW_GET_NODE_INFORMATION_CFM";
    GetAllNodesInformationReq          = 0x0202, "GW_GET_ALL_NODES_INFORMATION_REQ";
    GetAllNodesInformationCfm          = 0x0203, "GW_GET_ALL_NODES_INFORMATION_CFM";
    GetAllNodesInformationNtf          = 0x0204, "GW_GET_ALL_NODES_INFORMATION_NTF";
    GetAllNodesInformationFinishedNtf  = 0x0205, "GW_GET_ALL_NODES_INFORMATION_FINISHED_NTF";
    SetNodeVariationReq                = 0x0206, "GW_SET_NODE_VARIATION_REQ";
    SetNodeVariationCfm                = 0x0207, "GW_SET_NODE_VARIATION_CFM";
    SetNodeNameReq                     = 0x0208, "GW_SET_NODE_NAME_REQ";
    SetNodeNameCfm                     = 0x0209, "GW_SET_NODE_NAME_CFM";
    NodeInformationChangedNtf          = 0x020c, "GW_NODE_INFORMATION_CHANGED_NTF";
    SetNodeOrderAndPlacementReq        = 0x020d, "GW_SET_NODE_ORDER_AND_PLACEMENT_REQ";
    SetNodeOrderAndPlacementCfm        = 0x020e, "GW_SET_NODE_ORDER_AND_PLACEMENT_CFM";
    GetNodeInformationNtf              = 0x0210, "GW_GET_NODE_INFORMATION_NTF";
    NodeStatePositionChangedNtf        = 0x0211, "GW_NODE_STATE_POSITION_CHANGED_NTF";
    GetGroupInformationReq             = 0x0220, "GW_GET_GROUP_INFORMATION_REQ";
    GetGroupInformationCfm             = 0x0221, "GW_GET_GROUP_INFORMATION_CFM";
    SetGroupInformationReq             = 0x0222, "GW_SET_GROUP_INFORMATION_REQ";
    SetGroupInformationCfm             = 0x0223, "GW_SET_GROUP_INFORMATION_CFM";
    GroupInformationChangedNtf         = 0x0224, "GW_GROUP_INFORMATION_CHANGED_NTF";
    DeleteGroupReq                     = 0x0225, "GW_DELETE_GROUP_REQ";
    DeleteGroupCfm                     = 0x0226, "GW_DELETE_GROUP_CFM";
    NewGroupReq                        = 0x0227, "GW_NEW_GROUP_REQ";
    NewGroupCfm                        = 0x0228, "GW_NEW_GROUP_CFM";
    GetAllGroupsInformationReq         = 0x0229, "GW_GET_ALL_GROUPS_INFORMATION_REQ";
    GetAllGroupsInformationCfm         = 0x022a, "GW_GET_ALL_GROUPS_INFORMATION_CFM";
    GetAllGroupsInformationNtf         = 0x022b, "GW_GET_ALL_GROUPS_INFORMATION_NTF";
    GetAllGroupsInformationFinishedNtf = 0x022c, "GW_GET_ALL_GROUPS_INFORMATION_FINISHED_NTF";
    GroupDeletedNtf                    = 0x022d, "GW_GROUP_DELETED_NTF";
    GetGroupInformationNtf             = 0x0230, "GW_GET_GROUP_INFORMATION_NTF";
    HouseStatusMonitorEnableReq        = 0x0240, "GW_HOUSE_STATUS_MONITOR_ENABLE_REQ";
    HouseStatusMonitorEnableCfm        = 0x0241, "GW_HOUSE_STATUS_MONITOR_ENABLE_CFM";
    HouseStatusMonitorDisableReq       = 0x0242, "GW_HOUSE_STATUS_MONITOR_DISABLE_REQ";
    HouseStatusMonitorDisableCfm       = 0x0243, "GW_HOUSE_STATUS_MONITOR_DISABLE_CFM";
    CommandSendReq                     = 0x0300, "GW_COMMAND_SEND_REQ";
    CommandSendCfm                     = 0x0301, "GW_COMMAND_SEND_CFM";
    CommandRunStatusNtf                = 0x0302, "GW_COMMAND_RUN_STATUS_NTF";
    CommandRemainingTimeNtf            = 0x0303, "GW_COMMAND_REMAINING_TIME_NTF";
    SessionFinishedNtf                 = 0x0304, "GW_SESSION_FINISHED_NTF";
    StatusRequestReq                   = 0x0305, "GW_STATUS_REQUEST_REQ";
    StatusRequestCfm                   = 0x0306, "GW_STATUS_REQUEST_CFM";
    StatusRequestNtf                   = 0x0307, "GW_STATUS_REQUEST_NTF";
    WinkSendReq                        = 0x0308, "GW_WINK_SEND_REQ";
    WinkSendCfm                        = 0x0309, "GW_WINK_SEND_CFM";
    WinkSendNtf                        = 0x030a, "GW_WINK_SEND_NTF";
    SetLimitationReq                   = 0x0310, "GW_SET_LIMITATION_REQ";
    SetLimitationCfm                   = 0x0311, "GW_SET_LIMITATION_CFM";
    GetLimitationStatusReq             = 0x0312, "GW_GET_LIMITATION_STATUS_REQ";
    GetLimitationStatusCfm             = 0x0313, "GW_GET_LIMITATION_STATUS_CFM";
    LimitationStatusNtf                = 0x0314, "GW_LIMITATION_STATUS_NTF";
    ModeSendReq                        = 0x0320, "GW_MODE_SEND_REQ";
    ModeSendCfm                        = 0x0321, "GW_MODE_SEND_CFM";
    ModeSendNtf                        = 0x0322, "GW_MODE_SEND_NTF";
    InitializeSceneReq                 = 0x0400, "GW_INITIALIZE_SCENE_REQ";
    InitializeSceneCfm                 = 0x0401, "GW_INITIALIZE_SCENE_CFM";
    InitializeSceneNtf                 = 0x0402, "GW_INITIALIZE_SCENE_NTF";
    InitializeSceneCancelReq           = 0x0403, "GW_INITIALIZE_SCENE_CANCEL_REQ";
    InitializeSceneCancelCfm           = 0x0404, "GW_INITIALIZE_SCENE_CANCEL_CFM";
    RecordSceneReq                     = 0x0405, "GW_RECORD_SCENE_REQ";
    RecordSceneCfm                     = 0x0406, "GW_RECORD_SCENE_CFM";
    RecordSceneNtf                     = 0x0407, "GW_RECORD_SCENE_NTF";
    DeleteSceneReq                     = 0x0408, "GW_DELETE_SCENE_REQ";
    DeleteSceneCfm                     = 0x0409, "GW_DELETE_SCENE_CFM";
    RenameSceneReq                     = 0x040a, "GW_RENAME_SCENE_REQ";
    RenameSceneCfm                     = 0x040b, "GW_RENAME_SCENE_CFM";
    GetSceneListReq                    = 0x040c, "GW_GET_SCENE_LIST_REQ";
    GetSceneListCfm                    = 0x040d, "GW_GET_SCENE_LIST_CFM";
    GetSceneListNtf                    = 0x040e, "GW_GET_SCENE_LIST_NTF";
    GetSceneInfoamationReq             = 0x040f, "GW_GET_SCENE_INFOAMATION_REQ";
    GetSceneInfoamationCfm             = 0x0410, "GW_GET_SCENE_INFOAMATION_CFM";
    GetSceneInfoamationNtf             = 0x0411, "GW_GET_SCENE_INFOAMATION_NTF";
    ActivateSceneReq                   = 0x0412, "GW_ACTIVATE_SCENE_REQ";
    ActivateSceneCfm                   = 0x0413, "GW_ACTIVATE_SCENE_CFM";
    StopSceneReq                       = 0x0415, "GW_STOP_SCENE_REQ";
    StopSceneCfm                       = 0x0416, "GW_STOP_SCENE_CFM";
    SceneInformationChangedNtf         = 0x0419, "GW_SCENE_INFORMATION_CHANGED_NTF";
    ActivateProductgroupReq            = 0x0447, "GW_ACTIVATE_PRODUCTGROUP_REQ";
    ActivateProductgroupCfm            = 0x0448, "GW_ACTIVATE_PRODUCTGROUP_CFM";
    ActivateProductgroupNtf            = 0x0449, "GW_ACTIVATE_PRODUCTGROUP_NTF";
    GetContactInputLinkListReq         = 0x0460, "GW_GET_CONTACT_INPUT_LINK_LIST_REQ";
    GetContactInputLinkListCfm         = 0x0461, "GW_GET_CONTACT_INPUT_LINK_LIST_CFM";
    SetContactInputLinkReq             = 0x0462, "GW_SET_CONTACT_INPUT_LINK_REQ";
    SetContactInputLinkCfm             = 0x0463, "GW_SET_CONTACT_INPUT_LINK_CFM";
    RemoveContactInputLinkReq          = 0x0464, "GW_REMOVE_CONTACT_INPUT_LINK_REQ";
    RemoveContactInputLinkCfm          = 0x0465, "GW_REMOVE_CONTACT_INPUT_LINK_CFM";
    GetActivationLogHeaderReq          = 0x0500, "GW_GET_ACTIVATION_LOG_HEADER_REQ";
    GetActivationLogHeaderCfm          = 0x0501, "GW_GET_ACTIVATION_LOG_HEADER_CFM";
    ClearActivationLogReq              = 0x0502, "GW_CLEAR_ACTIVATION_LOG_REQ";
    ClearActivationLogCfm              = 0x0503, "GW_CLEAR_ACTIVATION_LOG_CFM";
    GetActivationLogLineReq            = 0x0504, "GW_GET_ACTIVATION_LOG_LINE_REQ";
    GetActivationLogLineCfm            = 0x0505, "GW_GET_ACTIVATION_LOG_LINE_CFM";
    ActivationLogUpdatedNtf            = 0x0506, "GW_ACTIVATION_LOG_UPDATED_NTF";
    GetMultipleActivationLogLinesReq   = 0x0507, "GW_GET_MULTIPLE_ACTIVATION_LOG_LINES_REQ";
    GetMultipleActivationLogLinesNtf   = 0x0508, "GW_GET_MULTIPLE_ACTIVATION_LOG_LINES_NTF";
    GetMultipleActivationLogLinesCfm   = 0x0509, "GW_GET_MULTIPLE_ACTIVATION_LOG_LINES_CFM";
    SetUtcReq                          = 0x2000, "GW_SET_UTC_REQ";
    SetUtcCfm                          = 0x2001, "GW_SET_UTC_CFM";
    RtcSetTimeZoneReq                  = 0x2002, "GW_RTC_SET_TIME_ZONE_REQ";
    RtcSetTimeZoneCfm                  = 0x2003, "GW_RTC_SET_TIME_ZONE_CFM";
    GetLocalTimeReq                    = 0x2004, "GW_GET_LOCAL_TIME_REQ";
    GetLocalTimeCfm                    = 0x2005, "GW_GET_LOCAL_TIME_CFM";
    PasswordEnterReq                   = 0x3000, "GW_PASSWORD_ENTER_REQ";
    PasswordEnterCfm                   = 0x3001, "GW_PASSWORD_ENTER_CFM";
    PasswordChangeReq                  = 0x3002, "GW_PASSWORD_CHANGE_REQ";
    PasswordChangeCfm                  = 0x3003, "GW_PASSWORD_CHANGE_CFM";
    PasswordChangeNtf                  = 0x3004, "GW_PASSWORD_CHANGE_NTF";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_codes_from_the_specification() {
        assert_eq!(Command::try_from(0x0000), Ok(Command::ErrorNtf));
        assert_eq!(Command::try_from(0x000C), Ok(Command::GetStateReq));
        assert_eq!(Command::try_from(0x3000), Ok(Command::PasswordEnterReq));
    }

    #[test]
    fn rejects_a_code_the_specification_does_not_define() {
        assert_eq!(Command::try_from(0xFFFF), Err(UnknownCommand(0xFFFF)));
    }

    #[test]
    fn round_trips_every_command() {
        for code in 0..=u16::MAX {
            if let Ok(command) = Command::try_from(code) {
                assert_eq!(command.code(), code);
            }
        }
    }

    #[test]
    fn prints_the_specification_name() {
        assert_eq!(
            Command::CsGetSystemtableDataNtf.to_string(),
            "GW_CS_GET_SYSTEMTABLE_DATA_NTF"
        );
    }
}
