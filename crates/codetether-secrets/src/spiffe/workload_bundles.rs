//! Fetch the first JWT bundle snapshot from `SpiffeWorkloadAPI/FetchJWTBundles`.

use super::{
    bundle_set::BundleSet,
    proto::{JwtBundlesRequest, JwtBundlesResponse},
    workload_channel::workload_request,
};
use anyhow::{Result, anyhow};
use tonic::{Code, client::Grpc, codegen::http::uri::PathAndQuery, transport::Channel};
use tonic_prost::ProstCodec;

pub(super) async fn fetch_bundles(conn: Channel) -> Result<Option<BundleSet>> {
    let mut grpc = Grpc::new(conn);
    grpc.ready()
        .await
        .map_err(|_| anyhow!("SPIRE Workload API bundle channel is not ready"))?;
    let result = grpc
        .server_streaming::<JwtBundlesRequest, JwtBundlesResponse, _>(
            workload_request(JwtBundlesRequest {}),
            PathAndQuery::from_static("/spiffe.workload.SpiffeWorkloadAPI/FetchJWTBundles"),
            ProstCodec::default(),
        )
        .await;
    let mut stream = match result {
        Ok(resp) => resp.into_inner(),
        Err(status) if status.code() == Code::Unimplemented => return Ok(None),
        Err(status) => return Err(anyhow!("SPIRE FetchJWTBundles failed: {}", status.code())),
    };
    let Some(msg) = stream
        .message()
        .await
        .map_err(|status| anyhow!("SPIRE bundle stream failed: {}", status.code()))?
    else {
        return Ok(None);
    };
    Ok(Some(BundleSet::from_wire(msg.bundles)?))
}
