use super::setup::SetupCommand;

/// All CLI subcommands. Each variant maps 1:1 to a service method.
pub enum CliCommand {
    HealthCheck,
    Array,
    Disks,
    Docker,
    DockerLogs {
        id: String,
        tail: Option<i64>,
    },
    Vms,
    Server,
    Info,
    Shares,
    Notifications,
    LogFiles,
    LogFile {
        path: String,
        lines: Option<i64>,
        start_line: Option<i64>,
    },
    Services,
    Network,
    Ups,
    UpsConfig,
    Metrics,
    Plugins,
    ParityHistory,
    Vars,
    Registration,
    Flash,
    Rclone,
    RemoteAccess,
    Connect,
    Online,
    SystemTime,
    InstalledUnraidPlugins,
    IsSsoEnabled,
    PublicOidcProviders,
    OidcProviders,
    OidcConfiguration,
    ApiKeys,
    ApiKeyPossibleRoles,
    ApiKeyPossiblePermissions,
    GetAvailableAuthActions,
    GetApiKeyCreationFormSchema,
    Config,
    Settings,
    Display,
    Customization,
    InternalBootContext,
    Me,
    Owner,
    Servers,
    IsFreshInstall,
    PublicTheme,
    NetworkInterfaces,
    TimeZoneOptions,
    AssignableDisks,
    PluginInstallOperations,
    Cloud,
    ApiKey(String),
    Disk(String),
    OidcProvider(String),
    UpsDeviceById(String),
    PluginInstallOperation(String),
    ValidateOidcSession(String),
    GetPermissionsForRoles(Vec<String>),
    PreviewEffectivePermissions(Option<Vec<String>>),
    RecalculateOverview,
    DeleteArchivedNotifications,
    ArchiveNotification(String),
    CreateNotification {
        title: String,
        subject: String,
        description: String,
        importance: String,
        link: Option<String>,
    },
    VmStart(String),
    VmStop(String),
    VmPause(String),
    VmResume(String),
    VmForceStop(String),
    VmReboot(String),
    VmReset(String),
    DockerStart(String),
    DockerStop(String),
    DockerRestart(String),
    DockerPause(String),
    DockerUnpause(String),
    DockerUpdateContainer(String),
    DockerRemoveContainer(String),
    DockerUpdateContainers(Vec<String>),
    DockerUpdateAllContainers,
    DockerCreateFolder {
        name: String,
        parent_id: Option<String>,
        children_ids: Option<Vec<String>>,
    },
    DockerCreateFolderWithItems {
        name: String,
        parent_id: Option<String>,
        source_entry_ids: Option<Vec<String>>,
        position: Option<f64>,
    },
    DockerSetFolderChildren {
        folder_id: Option<String>,
        children_ids: Vec<String>,
    },
    DockerDeleteEntries(Vec<String>),
    DockerMoveEntriesToFolder {
        source_entry_ids: Vec<String>,
        destination_folder_id: String,
    },
    DockerMoveItemsToPosition {
        source_entry_ids: Vec<String>,
        destination_folder_id: String,
        position: f64,
    },
    DockerRenameFolder {
        folder_id: String,
        new_name: String,
    },
    RefreshDockerDigests,
    ResetDockerTemplateMappings,
    SyncDockerTemplatePaths,
    CustomizationSetLocale(String),
    CustomizationSetTheme(String),
    ArraySetState(String),
    ArrayAddDiskToArray(String),
    ArrayRemoveDiskFromArray(String),
    /// Mount, unmount or clear statistics: Unraid ignores all three, so these only explain.
    ArrayDiskCommand(&'static str),
    ParityCheckStart(bool),
    ParityCheckPause,
    ParityCheckResume,
    ParityCheckCancel,
    ApiKeyCreate(String),
    ApiKeyAddRole(String, String),
    ApiKeyRemoveRole(String, String),
    ApiKeyDelete(Vec<String>),
    ApiKeyUpdate(String),
    RcloneCreateRemote(String, String),
    RcloneDeleteRemote(String),
    UnraidPluginsInstallPlugin(String),
    UnraidPluginsInstallLanguage(String),
    OnboardingComplete,
    OnboardingReset,
    OnboardingBypass,
    OnboardingClearOverride,
    OnboardingClose,
    OnboardingOpen,
    OnboardingResume,
    OnboardingRefreshInternalBootContext,
    OnboardingCreateInternalBootPool {
        pool_name: String,
        devices: Vec<String>,
        boot_size_mib: i32,
        update_bios: bool,
        reboot: Option<bool>,
    },
    ArchiveNotifications(Vec<String>),
    UnarchiveNotifications(Vec<String>),
    UnreadNotification(String),
    ArchiveAll(Option<String>),
    UnarchiveAll(Option<String>),
    UpdateServerIdentity(String),
    ConnectSignOut,
    ConnectSignIn(String),
    SetupRemoteAccess {
        access_type: String,
        forward_type: Option<String>,
        port: Option<i32>,
    },
    UpdateApiSettings {
        access_type: Option<String>,
        forward_type: Option<String>,
        port: Option<i32>,
    },
    UpdateSshSettings {
        enabled: bool,
        port: i32,
    },
    InitiateFlashBackup {
        remote_name: String,
        source_path: String,
        destination_path: String,
    },
    NotifyIfUnique {
        title: String,
        subject: String,
        description: String,
        importance: String,
        link: Option<String>,
    },
    /// Lists the configured servers. Not a service method: it asks all of them.
    ServersConfigured,
    Doctor,
    /// Says how to let this server use the host helper on a server's box.
    HostAdd,
    Setup(SetupCommand),
}

impl CliCommand {
    /// Whether the command goes to one Unraid server, so `--server` means something.
    pub fn asks_one_server(&self) -> bool {
        !matches!(
            self,
            Self::ServersConfigured | Self::Doctor | Self::Setup(_)
        )
    }

    /// Whether the command only looks. A command missing here counts as a change,
    /// so with several servers it asks for `--server` rather than use the default.
    pub fn only_reads(&self) -> bool {
        matches!(
            self,
            Self::Array
                | Self::Disks
                | Self::Docker
                | Self::DockerLogs { .. }
                | Self::Vms
                | Self::Server
                | Self::Info
                | Self::Shares
                | Self::Notifications
                | Self::LogFiles
                | Self::LogFile { .. }
                | Self::Services
                | Self::Network
                | Self::Ups
                | Self::UpsConfig
                | Self::Metrics
                | Self::Plugins
                | Self::ParityHistory
                | Self::Vars
                | Self::Registration
                | Self::Flash
                | Self::Rclone
                | Self::RemoteAccess
                | Self::Connect
                | Self::Online
                | Self::SystemTime
                | Self::InstalledUnraidPlugins
                | Self::IsSsoEnabled
                | Self::PublicOidcProviders
                | Self::OidcProviders
                | Self::OidcConfiguration
                | Self::ApiKeys
                | Self::ApiKeyPossibleRoles
                | Self::ApiKeyPossiblePermissions
                | Self::GetAvailableAuthActions
                | Self::GetApiKeyCreationFormSchema
                | Self::Config
                | Self::Settings
                | Self::Display
                | Self::Customization
                | Self::InternalBootContext
                | Self::Me
                | Self::Owner
                | Self::Servers
                | Self::IsFreshInstall
                | Self::PublicTheme
                | Self::NetworkInterfaces
                | Self::TimeZoneOptions
                | Self::AssignableDisks
                | Self::PluginInstallOperations
                | Self::Cloud
                | Self::ApiKey(_)
                | Self::Disk(_)
                | Self::OidcProvider(_)
                | Self::UpsDeviceById(_)
                | Self::PluginInstallOperation(_)
                | Self::ValidateOidcSession(_)
                | Self::GetPermissionsForRoles(_)
                | Self::PreviewEffectivePermissions(_)
        )
    }
}

#[cfg(test)]
mod tests {
    use unraid_rmcp::mcp::{data_action_names, write_action_names};

    use super::CliCommand;

    /// CLI commands whose name isn't the action's with hyphens.
    const RENAMED: &[(&str, &str)] = &[
        ("docker_logs", "docker logs"),
        ("log_file", "log"),
        ("rclone_create_r_clone_remote", "rclone-create-remote"),
        ("rclone_delete_r_clone_remote", "rclone-delete-remote"),
        ("onboarding_complete_onboarding", "onboarding-complete"),
        ("onboarding_reset_onboarding", "onboarding-reset"),
        ("onboarding_bypass_onboarding", "onboarding-bypass"),
        (
            "onboarding_clear_onboarding_override",
            "onboarding-clear-override",
        ),
        ("onboarding_close_onboarding", "onboarding-close"),
        ("onboarding_open_onboarding", "onboarding-open"),
        ("onboarding_resume_onboarding", "onboarding-resume"),
    ];

    /// Parse an action's command with however many arguments it needs.
    fn command_for(action: &str) -> Option<CliCommand> {
        let name = RENAMED
            .iter()
            .find(|(renamed, _)| *renamed == action)
            .map_or_else(|| action.replace('_', "-"), |(_, name)| (*name).to_owned());
        (0..6).find_map(|count| {
            let mut args: Vec<String> = name.split(' ').map(str::to_owned).collect();
            args.extend((0..count).map(|_| "1".to_owned()));
            CliCommand::parse(&args).ok().map(|(command, _)| command)
        })
    }

    /// With several servers a read may use the default, so a change listed as a
    /// read would run on a server nobody named.
    #[test]
    fn reads_and_changes_match_the_mcp_scopes() {
        let mut missing = Vec::new();
        for (actions, read) in [(data_action_names(), true), (write_action_names(), false)] {
            for action in actions {
                match command_for(action) {
                    Some(command) => assert_eq!(command.only_reads(), read, "{action}"),
                    None => missing.push(action),
                }
            }
        }
        // These take objects, so they have no CLI form.
        let mcp_only = [
            "docker_update_view_preferences",
            "docker_update_autostart_configuration",
            "onboarding_set_onboarding_override",
            "configure_ups",
            "update_system_time",
            "update_temperature_config",
            "add_plugin",
            "remove_plugin",
            "enable_dynamic_remote_access",
            "update_settings",
        ];
        assert_eq!(missing, mcp_only);
    }

    #[test]
    fn a_word_that_is_neither_true_nor_false_turns_nothing_off() {
        let parse = |enabled: &str| {
            let args = ["update-ssh-settings", enabled, "22"].map(str::to_owned);
            CliCommand::parse(&args)
        };
        assert!(parse("TRUE").is_ok() && parse("false").is_ok());
        assert!(parse("on").is_err() && parse("ture").is_err());
    }
}
