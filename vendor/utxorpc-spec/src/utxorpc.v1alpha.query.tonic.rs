// @generated
/// Generated client implementations.
pub mod query_service_client {
    #![allow(unused_variables, dead_code, missing_docs, clippy::let_unit_value)]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    /** Service definition for querying the state of the chain.
*/
    #[derive(Debug, Clone)]
    pub struct QueryServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl<T> QueryServiceClient<T>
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
        ) -> QueryServiceClient<InterceptedService<T, F>>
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
        pub async fn read_params(
            &mut self,
            request: impl tonic::IntoRequest<super::ReadParamsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReadParamsResponse>,
            tonic::Status,
        > { unreachable!() 



















}
        ///
        pub async fn read_utxos(
            &mut self,
            request: impl tonic::IntoRequest<super::ReadUtxosRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReadUtxosResponse>,
            tonic::Status,
        > { unreachable!() 



















}
        ///
        pub async fn search_utxos(
            &mut self,
            request: impl tonic::IntoRequest<super::SearchUtxosRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SearchUtxosResponse>,
            tonic::Status,
        > { unreachable!() 



















}
        ///
        pub async fn read_data(
            &mut self,
            request: impl tonic::IntoRequest<super::ReadDataRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReadDataResponse>,
            tonic::Status,
        > { unreachable!() 



















}
    }
}
/// Generated server implementations.
pub mod query_service_server {
    #![allow(unused_variables, dead_code, missing_docs, clippy::let_unit_value)]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with QueryServiceServer.
    #[async_trait]
    pub trait QueryService: Send + Sync + 'static {
        ///
        async fn read_params(
            &self,
            request: tonic::Request<super::ReadParamsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReadParamsResponse>,
            tonic::Status,
        >;
        ///
        async fn read_utxos(
            &self,
            request: tonic::Request<super::ReadUtxosRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReadUtxosResponse>,
            tonic::Status,
        >;
        ///
        async fn search_utxos(
            &self,
            request: tonic::Request<super::SearchUtxosRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SearchUtxosResponse>,
            tonic::Status,
        >;
        ///
        async fn read_data(
            &self,
            request: tonic::Request<super::ReadDataRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReadDataResponse>,
            tonic::Status,
        >;
    }
    /** Service definition for querying the state of the chain.
*/
    #[derive(Debug)]
    pub struct QueryServiceServer<T: QueryService> {
        inner: _Inner<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    struct _Inner<T>(Arc<T>);
    impl<T: QueryService> QueryServiceServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for QueryServiceServer<T>
    where
        T: QueryService,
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
    impl<T: QueryService> Clone for QueryServiceServer<T> {
        fn clone(&self) -> Self { unreachable!() 








}
    }
    impl<T: QueryService> Clone for _Inner<T> {
        fn clone(&self) -> Self { unreachable!() 

}
    }
    impl<T: std::fmt::Debug> std::fmt::Debug for _Inner<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unreachable!() 

}
    }
    impl<T: QueryService> tonic::server::NamedService for QueryServiceServer<T> {
        const NAME: &'static str = "utxorpc.v1alpha.query.QueryService";
    }
}
