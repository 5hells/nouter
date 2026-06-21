pub mod core;
pub mod cors;
pub mod extractors;
pub mod exceptions;
pub mod factory;
pub mod middleware;
pub mod guards;
pub mod interceptors;
pub mod pipes;
pub mod filters;
pub mod services;

pub use nouter_macros::*;

pub use factory::NestApplication;
pub use core::{Module, Routes, Controller, ControllerEntry, ModuleEntry, ProviderEntry, build_router};
pub use cors::{CorsOptions, CorsMethod};
pub use extractors::ValidatedBody;
pub use exceptions::HttpException;

pub use middleware::{AuthMiddleware, LoggingMiddleware, CorsMiddleware};
pub use guards::{Guard, RolesGuard, AuthGuard, ThrottleGuard};
pub use interceptors::{Interceptor, LoggingInterceptor, TimeoutInterceptor, CacheInterceptor};
pub use pipes::{Pipe, ValidationPipe, ParseIntPipe, ParseBoolPipe};
pub use filters::{ExceptionFilter, HttpExceptionFilter, ValidationExceptionFilter, AllExceptionsFilter};

pub use axum::{
    extract::{Json, Path, Query, State, Extension},
    response::IntoResponse,
    Router,
    middleware as axum_middleware,
};

pub mod prelude {
    pub use crate::core::{
        Controller, Injectable, Module, ProviderRegistry, Routes,
        ProviderEntry, ControllerEntry, ModuleEntry, MiddlewareEntry,
        GuardEntry, InterceptorEntry, PipeEntry, ExceptionFilterEntry,
        NestMiddleware, Guard, Interceptor, Pipe, ExceptionFilter,
    };
    pub use crate::factory::NestApplication;
    pub use crate::cors::{CorsOptions, CorsMethod};
    pub use crate::extractors::ValidatedBody;
    pub use crate::exceptions::HttpException;
    pub use crate::middleware::{AuthMiddleware, LoggingMiddleware, CorsMiddleware};
    pub use crate::guards::{RolesGuard, AuthGuard, ThrottleGuard};
    pub use crate::interceptors::{LoggingInterceptor, TimeoutInterceptor, CacheInterceptor};
    pub use crate::{ValidationPipe, ParseIntPipe, ParseBoolPipe};
    pub use crate::filters::{HttpExceptionFilter, ValidationExceptionFilter, AllExceptionsFilter};
    pub use crate::{
        controller, injectable, dto, module, routes,
        get, post, put, delete, patch, options, head,
        use_guards, use_interceptors, use_pipes, use_filters,
    };
    pub use axum::{
        extract::{Json, Path, Query, State, Extension},
        response::IntoResponse,
        middleware,
    };
    pub use validator::Validate;
}

pub type NestFactory = NestApplication;
