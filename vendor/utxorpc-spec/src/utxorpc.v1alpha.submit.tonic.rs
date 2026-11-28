// @generated
/// Generated client implementations.
pub mod submit_service_client {
    #![allow(unused_variables, dead_code, missing_docs, clippy::let_unit_value)]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    /** Service definition for submitting transactions and checking their status.
*/
    #[derive(Debug, Clone)]
    pub struct SubmitServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl<T> SubmitServiceClient<T>
    where
        T: tonic::client::GrpcService<tonic::body::BoxBody>,
        T::Error: Into<StdError>,
        T::ResponseBody: Body<Data = Bytes> + Send + 'static,
        <T::ResponseBody as Body>::Error: Into<StdError> + Send,
    {
        pub fn new(inner: T) -> Self { unreachable!() 


}
        pub fn with_origin(inner: T, origin: Uri) -> Self { unreachable!() 


}
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> SubmitServiceClient<InterceptedService<T, F>>
        where
            F: tonic::service::Interceptor,
            T::ResponseBody: Default,
            T: tonic::codegen::Service<
                http::Request<tonic::body::BoxBody>,
                Response = http::Response<
                    <T as tonic::client::GrpcService<tonic::body::BoxBody>>::ResponseBody,
                >,
            >,
            <T as tonic::codegen::Service<
                http::Request<tonic::body::BoxBody>,
            >>::Error: Into<StdError> + Send + Sync,
        { unreachable!() 

}
        /// Compress requests with the given encoding.
        ///
        /// This requires the server to support it otherwise it might respond with an
        /// error.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self { unreachable!() 


}
        /// Enable decompressing responses.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self { unreachable!() 


}
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self { unreachable!() 


}
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self { unreachable!() 


}
        ///
        pub async fn eval_tx(
            &mut self,
            request: impl tonic::IntoRequest<super::EvalTxRequest>,
        ) -> std::result::Result<tonic::Response<super::EvalTxResponse>, tonic::Status> { unreachable!() 



















}
        ///
        pub async fn submit_tx(
            &mut self,
            request: impl tonic::IntoRequest<super::SubmitTxRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SubmitTxResponse>,
            tonic::Status,
        > { unreachable!() 



















}
        ///
        pub async fn wait_for_tx(
            &mut self,
            request: impl tonic::IntoRequest<super::WaitForTxRequest>,
        ) -> std::result::Result<
            tonic::Response<tonic::codec::Streaming<super::WaitForTxResponse>>,
            tonic::Status,
        > { unreachable!() 



















}
        ///
        pub async fn read_mempool(
            &mut self,
            request: impl tonic::IntoRequest<super::ReadMempoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReadMempoolResponse>,
            tonic::Status,
        > { unreachable!() 






















}
        ///
        pub async fn watch_mempool(
            &mut self,
            request: impl tonic::IntoRequest<super::WatchMempoolRequest>,
        ) -> std::result::Result<
            tonic::Response<tonic::codec::Streaming<super::WatchMempoolResponse>>,
            tonic::Status,
        > { unreachable!() 






















}
    }
}
/// Generated server implementations.
pub mod submit_service_server {
    #![allow(unused_variables, dead_code, missing_docs, clippy::let_unit_value)]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with SubmitServiceServer.
    #[async_trait]
    pub trait SubmitService: Send + Sync + 'static {
        ///
        async fn eval_tx(
            &self,
            request: tonic::Request<super::EvalTxRequest>,
        ) -> std::result::Result<tonic::Response<super::EvalTxResponse>, tonic::Status>;
        ///
        async fn submit_tx(
            &self,
            request: tonic::Request<super::SubmitTxRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SubmitTxResponse>,
            tonic::Status,
        >;
        /// Server streaming response type for the WaitForTx method.
        type WaitForTxStream: tonic::codegen::tokio_stream::Stream<
                Item = std::result::Result<super::WaitForTxResponse, tonic::Status>,
            >
            + Send
            + 'static;
        ///
        async fn wait_for_tx(
            &self,
            request: tonic::Request<super::WaitForTxRequest>,
        ) -> std::result::Result<tonic::Response<Self::WaitForTxStream>, tonic::Status>;
        ///
        async fn read_mempool(
            &self,
            request: tonic::Request<super::ReadMempoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReadMempoolResponse>,
            tonic::Status,
        >;
        /// Server streaming response type for the WatchMempool method.
        type WatchMempoolStream: tonic::codegen::tokio_stream::Stream<
                Item = std::result::Result<super::WatchMempoolResponse, tonic::Status>,
            >
            + Send
            + 'static;
        ///
        async fn watch_mempool(
            &self,
            request: tonic::Request<super::WatchMempoolRequest>,
        ) -> std::result::Result<
            tonic::Response<Self::WatchMempoolStream>,
            tonic::Status,
        >;
    }
    /** Service definition for submitting transactions and checking their status.
*/
    #[derive(Debug)]
    pub struct SubmitServiceServer<T: SubmitService> {
        inner: _Inner<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    struct _Inner<T>(Arc<T>);
    impl<T: SubmitService> SubmitServiceServer<T> {
        pub fn new(inner: T) -> Self { unreachable!() 

}
        pub fn from_arc(inner: Arc<T>) -> Self { unreachable!() 








}
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> InterceptedService<Self, F>
        where
            F: tonic::service::Interceptor,
        { unreachable!() 

}
        /// Enable decompressing requests with the given encoding.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self { unreachable!() 


}
        /// Compress responses with the given encoding, if the client supports it.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self { unreachable!() 


}
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self { unreachable!() 


}
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self { unreachable!() 


}
    }
    impl<T, B> tonic::codegen::Service<http::Request<B>> for SubmitServiceServer<T>
    where
        T: SubmitService,
        B: Body + Send + 'static,
        B::Error: Into<StdError> + Send + 'static,
    {
        type Response = http::Response<tonic::body::BoxBody>;
        type Error = std::convert::Infallible;
        type Future = BoxFuture<Self::Response, Self::Error>;
        fn poll_ready(
            &mut self,
            _cx: &mut Context<'_>,
        ) -> Poll<std::result::Result<(), Self::Error>> { unreachable!() 

}
        fn call(&mut self, req: http::Request<B>) -> Self::Future { unreachable!() 























































































































































































































































}
    }
    impl<T: SubmitService> Clone for SubmitServiceServer<T> {
        fn clone(&self) -> Self { unreachable!() 








}
    }
    impl<T: SubmitService> Clone for _Inner<T> {
        fn clone(&self) -> Self { unreachable!() 

}
    }
    impl<T: std::fmt::Debug> std::fmt::Debug for _Inner<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unreachable!() 

}
    }
    impl<T: SubmitService> tonic::server::NamedService for SubmitServiceServer<T> {
        const NAME: &'static str = "utxorpc.v1alpha.submit.SubmitService";
    }
}
