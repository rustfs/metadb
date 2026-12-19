use metadb_core::codec;
use metadb_raft::types::MetaDbTypeConfig;
use openraft::impls::leader_id_adv::LeaderId;
use openraft::vote::RaftLeaderId;
use openraft::{LogId, Vote};
use openraft_legacy::network_v1::AppendEntriesResponse;

#[test]
fn append_entries_replies_match_openraft_0_10_0_wire_format() {
    use AppendEntriesResponse::{Conflict, HigherVote, PartialSuccess, Success};

    let term = 3u64;
    let node_id = 7u64;
    let index = 11u64;
    let cases = [
        (Success, 0u32.to_le_bytes().to_vec()),
        (PartialSuccess(None), vec![1, 0, 0, 0, 0]),
        (
            PartialSuccess(Some(LogId::new(LeaderId::new(term, node_id), index))),
            [
                &[1, 0, 0, 0, 1][..],
                &term.to_le_bytes(),
                &node_id.to_le_bytes(),
                &index.to_le_bytes(),
            ]
            .concat(),
        ),
        (Conflict, 2u32.to_le_bytes().to_vec()),
        (
            HigherVote(Vote::new_committed(term, node_id)),
            [
                &3u32.to_le_bytes()[..],
                &term.to_le_bytes(),
                &node_id.to_le_bytes(),
                &[1],
            ]
            .concat(),
        ),
    ];

    for (reply, payload) in cases {
        assert_eq!(codec::serialize_serde(&reply).unwrap(), payload);
        let decoded: AppendEntriesResponse<MetaDbTypeConfig> =
            codec::deserialize_serde(&payload).unwrap();
        assert_eq!(decoded, reply);
    }
}
