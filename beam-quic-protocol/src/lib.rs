pub const VERSION: u8 = 1;
pub const DEFAULT_ALPN: &str = "beam-submit-v1";
pub const DEFAULT_MAX_FRAME_HEADER_BYTES: usize = 4096;
pub const DEFAULT_MAX_TRANSACTION_BYTES: usize = 1232;

/// JSON-RPC error codes Beam returns for simulation.
pub mod error_codes {
    /// The simulation failed; `simulateAndSendTransaction` did not send the
    /// transaction. As Solana's `sendTransaction` preflight, `data` holds the
    /// simulation `value`.
    pub const SIMULATION_FAILED: i64 = -32002;
    /// No Agave was fresh enough to simulate on; nothing was sent. Retrying
    /// later, or sending without simulation, is safe.
    pub const SIMULATION_UNAVAILABLE: i64 = -32005;
    /// `minContextSlot` is above the slot Beam simulated on.
    pub const MIN_CONTEXT_SLOT_NOT_REACHED: i64 = -32016;
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SubmitRequestHeader {
    pub version: u8,
    #[serde(default)]
    pub request_id: Option<String>,
    pub method: QuicMethod,
    #[serde(default)]
    pub provider: Option<Provider>,
    #[serde(default)]
    pub mode: RoutingMode,
    #[serde(default)]
    pub signature: Option<String>,
    /// `simulateTransaction` and `simulateAndSendTransaction` options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulation_config: Option<SimulationConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum QuicMethod {
    #[serde(rename = "sendTransaction")]
    SendTransaction,
    #[serde(rename = "sendTransactionFast")]
    SendTransactionFast,
    /// Simulates on the block being built now and returns the result. Bidirectional stream.
    #[serde(rename = "simulateTransaction")]
    SimulateTransaction,
    /// Simulates like `simulateTransaction` and sends only a successful
    /// transaction. Bidirectional stream.
    #[serde(rename = "simulateAndSendTransaction")]
    SimulateAndSendTransaction,
}

impl QuicMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SendTransaction => "sendTransaction",
            Self::SendTransactionFast => "sendTransactionFast",
            Self::SimulateTransaction => "simulateTransaction",
            Self::SimulateAndSendTransaction => "simulateAndSendTransaction",
        }
    }
}

/// The config object of Solana's JSON-RPC `simulateTransaction`, without
/// `commitment` and `encoding`: Beam always simulates on the block being built
/// and the transaction travels as raw bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationConfig {
    #[serde(default, skip_serializing_if = "is_false")]
    pub sig_verify: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub replace_recent_blockhash: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub inner_instructions: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accounts: Option<SimulationAccountsConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_context_slot: Option<u64>,
}

/// Accounts to return after the simulation, as in `simulateTransaction`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationAccountsConfig {
    pub addresses: Vec<String>,
    /// `base64` (default), `base64+zstd` or `jsonParsed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
}

fn is_false(value: &bool) -> bool {
    !value
}

/// Solana's JSON-RPC `simulateTransaction` result, as Agave returns it.
/// `value` deserializes into `solana_rpc_client_api::response::RpcSimulateTransactionResult`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SimulationResponse {
    pub context: SimulationContext,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationContext {
    /// The slot of the block the transaction was simulated in.
    pub slot: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_version: Option<String>,
}

impl SimulationResponse {
    /// The transaction error, in Solana's JSON form; `None` when it succeeded.
    pub fn err(&self) -> Option<&serde_json::Value> {
        self.value.get("err").filter(|err| !err.is_null())
    }

    pub fn units_consumed(&self) -> Option<u64> {
        self.value.get("unitsConsumed")?.as_u64()
    }

    pub fn logs(&self) -> Option<Vec<&str>> {
        self.value
            .get("logs")?
            .as_array()?
            .iter()
            .map(serde_json::Value::as_str)
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Bloxroute,
    Astralane,
    Nozomi,
    Manka,
}

impl Provider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bloxroute => "bloxroute",
            Self::Astralane => "astralane",
            Self::Nozomi => "nozomi",
            Self::Manka => "manka",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RoutingMode {
    #[default]
    Fastest,
    MevProtect,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SubmitResponse {
    pub version: u8,
    pub request_id: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<SubmitResponseResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<SubmitResponseError>,
    /// The simulation of `simulateTransaction` and `simulateAndSendTransaction`,
    /// also when the simulated transaction failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulation: Option<SimulationResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SubmitResponseResult {
    pub signature: String,
    pub provider: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SubmitResponseError {
    pub code: i64,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error("frame is too short")]
    TooShort,
    #[error("frame header is too large: {actual} > {max}")]
    HeaderTooLarge { actual: usize, max: usize },
    #[error("transaction is too large: {actual} > {max}")]
    TransactionTooLarge { actual: usize, max: usize },
    #[error("unsupported frame version: {0}")]
    UnsupportedVersion(u8),
    #[error("invalid json header: {0}")]
    InvalidHeader(#[source] serde_json::Error),
    #[error("invalid json response: {0}")]
    InvalidResponse(#[source] serde_json::Error),
}

pub fn encode_request(
    header: &SubmitRequestHeader,
    transaction: &[u8],
) -> Result<Vec<u8>, FrameError> {
    validate_version(header.version)?;
    let header_bytes = serde_json::to_vec(header).map_err(FrameError::InvalidHeader)?;
    let mut frame = Vec::with_capacity(4 + header_bytes.len() + transaction.len());
    frame.extend_from_slice(&(header_bytes.len() as u32).to_be_bytes());
    frame.extend_from_slice(&header_bytes);
    frame.extend_from_slice(transaction);
    Ok(frame)
}

pub fn decode_request(
    frame: &[u8],
    max_header_bytes: usize,
    max_transaction_bytes: usize,
) -> Result<(SubmitRequestHeader, Vec<u8>), FrameError> {
    if frame.len() < 4 {
        return Err(FrameError::TooShort);
    }
    let header_len = u32::from_be_bytes(frame[0..4].try_into().expect("slice len")) as usize;
    if header_len > max_header_bytes {
        return Err(FrameError::HeaderTooLarge {
            actual: header_len,
            max: max_header_bytes,
        });
    }
    if frame.len() < 4 + header_len {
        return Err(FrameError::TooShort);
    }
    let tx_len = frame.len() - 4 - header_len;
    if tx_len > max_transaction_bytes {
        return Err(FrameError::TransactionTooLarge {
            actual: tx_len,
            max: max_transaction_bytes,
        });
    }
    let header = serde_json::from_slice::<SubmitRequestHeader>(&frame[4..4 + header_len])
        .map_err(FrameError::InvalidHeader)?;
    validate_version(header.version)?;
    Ok((header, frame[4 + header_len..].to_vec()))
}

pub fn encode_response(response: &SubmitResponse) -> Result<Vec<u8>, FrameError> {
    validate_version(response.version)?;
    serde_json::to_vec(response).map_err(FrameError::InvalidResponse)
}

pub fn decode_response(response: &[u8]) -> Result<SubmitResponse, FrameError> {
    let response =
        serde_json::from_slice::<SubmitResponse>(response).map_err(FrameError::InvalidResponse)?;
    validate_version(response.version)?;
    Ok(response)
}

fn validate_version(version: u8) -> Result<(), FrameError> {
    if version == VERSION {
        Ok(())
    } else {
        Err(FrameError::UnsupportedVersion(version))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_frame_round_trips() {
        let header = SubmitRequestHeader {
            version: VERSION,
            request_id: Some("req-1".to_string()),
            method: QuicMethod::SendTransaction,
            provider: Some(Provider::Bloxroute),
            mode: RoutingMode::Fastest,
            signature: Some("sig".to_string()),
            simulation_config: None,
        };
        let frame = encode_request(&header, b"tx").unwrap();
        let (decoded, tx) = decode_request(&frame, 4096, 1232).unwrap();
        assert_eq!(decoded, header);
        assert_eq!(tx, b"tx");
    }

    #[test]
    fn supported_providers_round_trip_for_both_methods() {
        for provider in [
            Provider::Bloxroute,
            Provider::Astralane,
            Provider::Nozomi,
            Provider::Manka,
        ] {
            for method in [QuicMethod::SendTransaction, QuicMethod::SendTransactionFast] {
                let header = SubmitRequestHeader {
                    version: VERSION,
                    request_id: None,
                    method,
                    provider: Some(provider),
                    mode: RoutingMode::Fastest,
                    signature: None,
                    simulation_config: None,
                };
                let frame = encode_request(&header, b"transaction").unwrap();
                let (decoded, tx) = decode_request(&frame, 4096, 1232).unwrap();
                assert_eq!(decoded, header);
                assert_eq!(tx, b"transaction");
                assert_eq!(serde_json::to_value(provider).unwrap(), provider.as_str());
            }
        }
        for removed in ["falcon", "raiden", "apex"] {
            assert!(serde_json::from_value::<Provider>(serde_json::json!(removed)).is_err());
        }
    }

    #[test]
    fn rejects_oversized_header_and_tx() {
        let header = SubmitRequestHeader {
            version: VERSION,
            request_id: None,
            method: QuicMethod::SendTransaction,
            provider: None,
            mode: RoutingMode::Fastest,
            signature: None,
            simulation_config: None,
        };
        let frame = encode_request(&header, b"12345").unwrap();
        assert!(matches!(
            decode_request(&frame, 1, 1232).unwrap_err(),
            FrameError::HeaderTooLarge { .. }
        ));
        assert!(matches!(
            decode_request(&frame, 4096, 1).unwrap_err(),
            FrameError::TransactionTooLarge { .. }
        ));
    }

    #[test]
    fn response_round_trips() {
        let response = SubmitResponse {
            version: VERSION,
            request_id: "req-1".to_string(),
            ok: true,
            result: Some(SubmitResponseResult {
                signature: "sig".to_string(),
                provider: "bloxroute".to_string(),
            }),
            error: None,
            simulation: None,
        };
        let encoded = encode_response(&response).unwrap();
        assert_eq!(decode_response(&encoded).unwrap(), response);
    }

    #[test]
    fn simulation_header_uses_json_rpc_config_names() {
        let header = SubmitRequestHeader {
            version: VERSION,
            request_id: None,
            method: QuicMethod::SimulateAndSendTransaction,
            provider: Some(Provider::Manka),
            mode: RoutingMode::Fastest,
            signature: None,
            simulation_config: Some(SimulationConfig {
                sig_verify: true,
                inner_instructions: true,
                accounts: Some(SimulationAccountsConfig {
                    addresses: vec!["acc".to_string()],
                    encoding: None,
                }),
                min_context_slot: Some(7),
                ..SimulationConfig::default()
            }),
        };
        let json = serde_json::to_value(&header).unwrap();
        assert_eq!(json["method"], "simulateAndSendTransaction");
        assert_eq!(
            json["simulation_config"],
            serde_json::json!({
                "sigVerify": true,
                "innerInstructions": true,
                "accounts": {"addresses": ["acc"]},
                "minContextSlot": 7
            })
        );
        let frame = encode_request(&header, b"tx").unwrap();
        assert_eq!(decode_request(&frame, 4096, 1232).unwrap().0, header);

        // 0.2 headers carry no simulation config.
        let old = br#"{"version":1,"method":"sendTransaction","mode":"fastest"}"#;
        let decoded: SubmitRequestHeader = serde_json::from_slice(old).unwrap();
        assert_eq!(decoded.simulation_config, None);
    }

    #[test]
    fn simulation_response_round_trips_and_exposes_common_fields() {
        let encoded = br#"{
            "version": 1,
            "request_id": "r",
            "ok": false,
            "error": {
                "code": -32002,
                "message": "Transaction simulation failed: Error processing Instruction 0: custom program error: 0x1",
                "data": {"err": {"InstructionError": [0, {"Custom": 1}]}, "unitsConsumed": 150}
            },
            "simulation": {
                "context": {"slot": 42, "apiVersion": "4.4.2"},
                "value": {"err": {"InstructionError": [0, {"Custom": 1}]}, "logs": ["a", "b"], "unitsConsumed": 150}
            }
        }"#;
        let response = decode_response(encoded).unwrap();
        assert_eq!(
            response.error.as_ref().unwrap().code,
            error_codes::SIMULATION_FAILED
        );
        let simulation = response.simulation.as_ref().unwrap();
        assert_eq!(simulation.context.slot, 42);
        assert_eq!(
            simulation.err(),
            Some(&serde_json::json!({"InstructionError": [0, {"Custom": 1}]}))
        );
        assert_eq!(simulation.units_consumed(), Some(150));
        assert_eq!(simulation.logs(), Some(vec!["a", "b"]));
        assert_eq!(
            decode_response(&encode_response(&response).unwrap()).unwrap(),
            response
        );

        let ok = SimulationResponse {
            context: SimulationContext {
                slot: 1,
                api_version: None,
            },
            value: serde_json::json!({"err": null}),
        };
        assert_eq!(ok.err(), None);
    }
}
