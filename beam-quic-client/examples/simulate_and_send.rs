use beam_quic_client::{
    BeamQuicClient, BeamQuicClientError, Provider, SimulateAndSendTransactionOptions,
    SimulateTransactionOptions, error_codes,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let endpoint =
        std::env::var("BEAM_QUIC_ENDPOINT").unwrap_or_else(|_| "127.0.0.1:9898".to_string());
    let api_key = std::env::var("BEAM_API_KEY")?;
    let tx_base64 = std::env::var("BEAM_TX_BASE64")?;

    let client = BeamQuicClient::connect(&endpoint, api_key).await?;

    let simulation = client
        .simulate_transaction_base64(&tx_base64, SimulateTransactionOptions::default())
        .await?;
    println!(
        "simulated in slot {}: err={:?} units={:?}",
        simulation.context.slot,
        simulation.err(),
        simulation.units_consumed()
    );

    match client
        .simulate_and_send_transaction_base64(
            &tx_base64,
            SimulateAndSendTransactionOptions {
                provider: Some(Provider::Manka),
                ..Default::default()
            },
        )
        .await
    {
        Ok(sent) => println!("signature={} provider={}", sent.signature, sent.provider),
        Err(BeamQuicClientError::Beam {
            code, simulation, ..
        }) if code == error_codes::SIMULATION_FAILED => {
            println!(
                "not sent, simulation failed: {:?}",
                simulation.and_then(|simulation| simulation.err().cloned())
            );
        }
        Err(err) => return Err(err.into()),
    }
    Ok(())
}
