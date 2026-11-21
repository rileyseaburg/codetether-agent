//! Unix domain socket gRPC call for `SpiffeWorkloadAPI/FetchJWTSVID`.

use super::{
    bundle_set::BundleSet,
    proto::{JwtSvidEntry, JwtSvidRequest, JwtSvidResponse},
    workload_bundles::fetch_bundles,
    workload_channel::{channel, workload_request},
    workload_select::select_entry,
};
use anyhow::{Result, anyhow};
use std::path::Path;
use tonic::{client::Grpc, codegen::http::uri::PathAndQuery};
use tonic_prost::ProstCodec;

pub(super) async fn fetch(
    socket: &Path,
    audience: &str,
    spiffe_id: Option<&str>,
) -> Result<(JwtSvidEntry, Option<BundleSet>)> {
    let conn = channel(socket).await?;
    let mut grpc = Grpc::new(conn.clone());
    grpc.ready()
        .await
        .map_err(|_| anyhow!("SPIRE Workload API channel is not ready"))?;
    let svid_resp: JwtSvidResponse = grpc
        .unary(
            workload_request(JwtSvidRequest {
                audience: vec![audience.to_owned()],
                spiffe_id: spiffe_id.unwrap_or_default().to_owned(),
            }),
            PathAndQuery::from_static("/spiffe.workload.SpiffeWorkloadAPI/FetchJWTSVID"),
            ProstCodec::default(),
        )
        .await
        .map_err(|status| anyhow!("SPIRE FetchJWTSVID failed: {}", status.code()))?
        .into_inner();
    let entry = select_entry(svid_resp.svids, spiffe_id)?;
    Ok((entry, fetch_bundles(conn).await?))
}
