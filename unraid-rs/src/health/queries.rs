//! What the health check reads. Each query is one source, so a source the API
//! can't answer costs that check only, not the whole report.
//!
//! These select fields that the plain read actions leave out (thresholds,
//! unmountable disks, port conflicts) without changing what those actions return.

use crate::gql_typed::schema;
use crate::gql_typed::{
    ArrayDiskStatus, ArrayState, BigInt, ContainerState, DateTime, DiskSmartStatus, MetricsMemory,
    MetricsReading, NotificationRead, ParityCheckStatus, SensorType, UpsDevice,
};

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query")]
pub(crate) struct ArraySource {
    pub array: Array,
}

#[derive(cynic::QueryFragment, Clone)]
#[cynic(graphql_type = "UnraidArray", rename_all = "camelCase")]
pub(crate) struct Array {
    pub state: ArrayState,
    pub boot: Option<BootDisk>,
    pub parity_check_status: Parity,
    pub parities: Vec<ArrayDisk>,
    pub disks: Vec<ArrayDisk>,
    pub caches: Vec<ArrayDisk>,
}

#[derive(cynic::QueryFragment, Clone)]
#[cynic(graphql_type = "ArrayDisk", rename_all = "camelCase")]
pub(crate) struct ArrayDisk {
    pub name: Option<String>,
    pub device: Option<String>,
    pub status: Option<ArrayDiskStatus>,
    pub rotational: Option<bool>,
    pub temp: Option<i32>,
    pub num_errors: Option<BigInt>,
    pub fs_size: Option<BigInt>,
    pub fs_free: Option<BigInt>,
    pub warning: Option<i32>,
    pub critical: Option<i32>,
    pub is_spinning: Option<bool>,
}

#[derive(cynic::QueryFragment, Clone)]
#[cynic(graphql_type = "ArrayDisk")]
pub(crate) struct BootDisk {
    pub device: Option<String>,
}

#[derive(cynic::QueryFragment, Clone)]
#[cynic(graphql_type = "ParityCheck")]
pub(crate) struct Parity {
    pub date: Option<DateTime>,
    pub status: ParityCheckStatus,
    pub errors: Option<i32>,
    pub progress: Option<i32>,
    pub correcting: Option<bool>,
    pub running: Option<bool>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query", rename_all = "camelCase")]
pub(crate) struct ParityHistorySource {
    pub parity_history: Vec<Parity>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query")]
pub(crate) struct DisksSource {
    pub disks: Vec<Disk>,
}

#[derive(cynic::QueryFragment, Clone)]
#[cynic(rename_all = "camelCase")]
pub(crate) struct Disk {
    pub device: String,
    pub smart_status: DiskSmartStatus,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query")]
pub(crate) struct DisplaySource {
    pub display: Thresholds,
}

/// Unraid's own settings. `warning`/`critical` are percent of a disk in use and
/// `hot`/`max` are °C, although the SDL describes all four as temperatures.
#[derive(cynic::QueryFragment, Clone)]
#[cynic(graphql_type = "InfoDisplay")]
pub(crate) struct Thresholds {
    pub warning: i32,
    pub critical: i32,
    pub hot: i32,
    pub max: Option<i32>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query")]
pub(crate) struct VarsSource {
    pub vars: Vars,
}

#[derive(cynic::QueryFragment, Clone)]
#[cynic(rename_all = "camelCase")]
pub(crate) struct Vars {
    pub fs_num_unmountable: Option<i32>,
    pub fs_unmountable_mask: Option<String>,
    pub config_valid: Option<bool>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query")]
pub(crate) struct MetricsSource {
    pub metrics: Metrics,
}

#[derive(cynic::QueryFragment)]
pub(crate) struct Metrics {
    pub memory: Option<MetricsMemory>,
    pub temperature: Option<Temperatures>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "TemperatureMetrics")]
pub(crate) struct Temperatures {
    pub sensors: Vec<Sensor>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "TemperatureSensor")]
pub(crate) struct Sensor {
    pub name: String,
    #[cynic(rename = "type")]
    pub kind: SensorType,
    pub current: MetricsReading,
    pub warning: Option<f64>,
    pub critical: Option<f64>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query")]
pub(crate) struct NotificationsSource {
    pub notifications: Notifications,
}

#[derive(cynic::QueryFragment)]
#[cynic(rename_all = "camelCase")]
pub(crate) struct Notifications {
    pub warnings_and_alerts: Vec<NotificationRead>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query")]
pub(crate) struct DockerSource {
    pub docker: Option<Docker>,
}

#[derive(cynic::QueryFragment)]
#[cynic(rename_all = "camelCase")]
pub(crate) struct Docker {
    pub containers: Vec<Container>,
}

#[derive(cynic::QueryFragment, Clone)]
#[cynic(graphql_type = "DockerContainer", rename_all = "camelCase")]
pub(crate) struct Container {
    pub id: crate::gql_typed::PrefixedID,
    pub names: Vec<String>,
    pub state: ContainerState,
    pub status: String,
    pub auto_start: bool,
}

/// Separate from the containers, because older Unraid API versions lack it.
#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query")]
pub(crate) struct PortConflictsSource {
    pub docker: Option<DockerPorts>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Docker", rename_all = "camelCase")]
pub(crate) struct DockerPorts {
    pub port_conflicts: PortConflicts,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "DockerPortConflicts", rename_all = "camelCase")]
pub(crate) struct PortConflicts {
    pub lan_ports: Vec<LanPortConflict>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "DockerLanPortConflict", rename_all = "camelCase")]
pub(crate) struct LanPortConflict {
    pub lan_ip_port: String,
    pub containers: Vec<PortConflictContainer>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "DockerPortConflictContainer")]
pub(crate) struct PortConflictContainer {
    pub id: crate::gql_typed::PrefixedID,
    pub name: String,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query", rename_all = "camelCase")]
pub(crate) struct UpsConfigSource {
    pub ups_configuration: UpsConfiguration,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "UPSConfiguration")]
pub(crate) struct UpsConfiguration {
    pub service: Option<String>,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "Query", rename_all = "camelCase")]
pub(crate) struct UpsSource {
    pub ups_devices: Vec<UpsDevice>,
}

#[derive(cynic::QueryVariables)]
pub(crate) struct LogVars {
    pub path: String,
    pub lines: Option<i32>,
}

#[derive(cynic::QueryFragment)]
#[cynic(
    graphql_type = "Query",
    variables = "LogVars",
    rename_all = "camelCase"
)]
pub(crate) struct LogSource {
    #[arguments(path: $path, lines: $lines)]
    pub log_file: LogContent,
}

#[derive(cynic::QueryFragment)]
#[cynic(graphql_type = "LogFileContent", rename_all = "camelCase")]
pub(crate) struct LogContent {
    pub content: String,
    pub total_lines: i32,
}
