//! Browser-style session-key submission and independent installed reply verification.
use candidate_platform::native::PreparedUpdate;
use ed25519_dalek::{Signer, SigningKey, pkcs8::EncodePublicKey};
use ic_testkit::pocket_ic::nonblocking::PocketIc;
use std::time::Duration;

pub(super) async fn dispatch_with_session(
    url: &reqwest::Url,
    account: &SigningKey,
    update: &PreparedUpdate,
) -> Result<(), Box<dyn std::error::Error>> {
    let session = SigningKey::from_bytes(&[23; 32]);
    let mut envelope: ic_transport_types::Envelope<'_> =
        serde_cbor::from_slice(update.envelope_bytes())?;
    let delegation = ic_transport_types::Delegation {
        pubkey: session
            .verifying_key()
            .to_public_key_der()?
            .as_bytes()
            .to_vec(),
        expiration: update.expiry(),
        targets: Some(vec![candid::Principal::from_slice(
            update.recipient().as_slice(),
        )]),
        permissions: None,
    };
    let signature = account.sign(&delegation.signable()).to_bytes().to_vec();
    envelope.sender_delegation = Some(vec![ic_transport_types::SignedDelegation {
        delegation,
        signature,
    }]);
    envelope.sender_sig = Some(
        session
            .sign(&envelope.content.to_request_id().signable())
            .to_bytes()
            .to_vec(),
    );
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .no_proxy()
        .build()?
        .post(url.join(&format!("api/v3/canister/{}/call", update.recipient()))?)
        .header("Content-Type", "application/cbor")
        .body(envelope.encode_bytes())
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

pub(super) async fn check(
    pic: &PocketIc,
    hub: candid::Principal,
    sender: candid::Principal,
    bytes: &[u8],
    certificate: &[u8],
    delegated: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let decoded = candidate_platform::certificate::decode_certificate(
        certificate,
        candidate_platform::certificate::CertificateDecodeLimits { bytes: 16384 },
    )?;
    assert_eq!(decoded.unverified().delegation.is_some(), delegated);
    let envelope = candidate_platform::ingress::decode_envelope(bytes, 4096)?;
    let content = serde_cbor::to_vec(&envelope.value.content)?;
    let frame = |content: &[u8], certificate: &[u8]| {
        [
            u32::try_from(content.len())
                .unwrap()
                .to_le_bytes()
                .as_slice(),
            content,
            certificate,
        ]
        .concat()
    };
    let proof = frame(&content, certificate);
    let verified = pic
        .update_call(hub, sender, "verify", proof.clone())
        .await
        .unwrap();
    let instructions = u64::from_le_bytes(verified[..8].try_into()?);
    assert_eq!(&verified[8..], [b"\x01".as_slice(), b"DIDL\0\0"].concat());
    assert!((1..1_000_000_000).contains(&instructions));
    println!(
        "Installed replicated reply: delegated={delegated} content={} certificate={} instructions={instructions}",
        content.len(),
        certificate.len()
    );
    let wrong_sender = pic
        .update_call(hub, candid::Principal::anonymous(), "verify", proof)
        .await
        .unwrap();
    assert_eq!(&wrong_sender[8..], &[0]);
    for oversized in [
        frame(&vec![0; 4097], certificate),
        frame(&content, &vec![0; 16385]),
    ] {
        let refusal = pic
            .update_call(hub, sender, "verify", oversized)
            .await
            .unwrap();
        assert_eq!(&refusal[8..], &[0]);
        assert!(u64::from_le_bytes(refusal[..8].try_into()?) < instructions);
    }
    Ok(())
}
