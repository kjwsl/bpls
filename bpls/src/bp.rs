pub(crate) struct Header {
    /// The length of the content part in bytes. This header is required.
    content_length: u64,
    /// The mime type of the content part. Defaults to application/vscode-jsonrpc; charset=utf-8
    content_type: String,
}

pub(crate) struct Content {
    /// The JSON RPC protocol version. Must be "2.0".
    jsonprc: String,
    /// The method to be invoked.
    method: String,
    /// The parameters for the method.
    params: String,


}
