// @ts-nocheck
import {
  createQuery
} from '@tanstack/svelte-query';
import type {
  CreateQueryOptions,
  CreateQueryResult,
  DataTag,
  QueryClient,
  QueryFunction,
  QueryKey
} from '@tanstack/svelte-query';

import type {
  JobResponse,
  JobSummary,
  ProblemSchema
} from '../models';

import { customFetch } from '../../http/orval-mutator';
import type { ErrorType } from '../../http/orval-mutator';


type SecondParameter<T extends (...args: never) => unknown> = Parameters<T>[1];



export type listJobsResponse200 = {
  data: JobSummary[]
  status: 200
}

export type listJobsResponse401 = {
  data: ProblemSchema
  status: 401
}

export type listJobsResponse500 = {
  data: ProblemSchema
  status: 500
}

export type listJobsResponseSuccess = (listJobsResponse200) & {
  headers: Headers;
};
export type listJobsResponseError = (listJobsResponse401 | listJobsResponse500) & {
  headers: Headers;
};

export type listJobsResponse = (listJobsResponseSuccess | listJobsResponseError)

export const getListJobsUrl = () => {




  return `/api/v1/jobs`
}

/**
 * @summary List your active and recently finished jobs, newest first
 */
export const listJobs = async ( options?: RequestInit): Promise<listJobsResponse> => {

  return customFetch<listJobsResponse>(getListJobsUrl(),
  {
    ...options,
    method: 'GET'


  }
);}





export const getListJobsQueryKey = () => {
    return [
    `/api/v1/jobs`
    ] as const;
    }


export const getListJobsQueryOptions = <TData = Awaited<ReturnType<typeof listJobs>>, TError = ErrorType<ProblemSchema>>( options?: { query?:Partial<CreateQueryOptions<Awaited<ReturnType<typeof listJobs>>, TError, TData>>, request?: SecondParameter<typeof customFetch>}
) => {

const {query: queryOptions, request: requestOptions} = options ?? {};

  const queryKey =  queryOptions?.queryKey ?? getListJobsQueryKey();



    const queryFn: QueryFunction<Awaited<ReturnType<typeof listJobs>>> = ({ signal }) => listJobs({ signal, ...requestOptions });





   return  { queryKey, queryFn, ...queryOptions} as CreateQueryOptions<Awaited<ReturnType<typeof listJobs>>, TError, TData> & { queryKey: DataTag<QueryKey, TData, TError> }
}

export type ListJobsQueryResult = NonNullable<Awaited<ReturnType<typeof listJobs>>>
export type ListJobsQueryError = ErrorType<ProblemSchema>


/**
 * @summary List your active and recently finished jobs, newest first
 */

export function createListJobs<TData = Awaited<ReturnType<typeof listJobs>>, TError = ErrorType<ProblemSchema>>(
  options?: () => { query?:Partial<CreateQueryOptions<Awaited<ReturnType<typeof listJobs>>, TError, TData>>, request?: SecondParameter<typeof customFetch>}
 , queryClient?: () => QueryClient
 ): CreateQueryResult<TData, TError> & { queryKey: DataTag<QueryKey, TData, TError> } {



  const query = createQuery(() => getListJobsQueryOptions(options?.()), queryClient) as CreateQueryResult<TData, TError> & { queryKey: DataTag<QueryKey, TData, TError> };

  return query
}






export type getJobResponse200 = {
  data: JobResponse
  status: 200
}

export type getJobResponse401 = {
  data: ProblemSchema
  status: 401
}

export type getJobResponse404 = {
  data: ProblemSchema
  status: 404
}

export type getJobResponse500 = {
  data: ProblemSchema
  status: 500
}

export type getJobResponseSuccess = (getJobResponse200) & {
  headers: Headers;
};
export type getJobResponseError = (getJobResponse401 | getJobResponse404 | getJobResponse500) & {
  headers: Headers;
};

export type getJobResponse = (getJobResponseSuccess | getJobResponseError)

export const getGetJobUrl = (id: string,) => {




  return `/api/v1/jobs/${id}`
}

/**
 * Returns immediately. Completed jobs include their result. Failed and expired jobs include an error message.
 * @summary Get your job's status and result
 */
export const getJob = async (id: string, options?: RequestInit): Promise<getJobResponse> => {

  return customFetch<getJobResponse>(getGetJobUrl(id),
  {
    ...options,
    method: 'GET'


  }
);}





export const getGetJobQueryKey = (id: string,) => {
    return [
    `/api/v1/jobs/${id}`
    ] as const;
    }


export const getGetJobQueryOptions = <TData = Awaited<ReturnType<typeof getJob>>, TError = ErrorType<ProblemSchema>>(id: string, options?: { query?:Partial<CreateQueryOptions<Awaited<ReturnType<typeof getJob>>, TError, TData>>, request?: SecondParameter<typeof customFetch>}
) => {

const {query: queryOptions, request: requestOptions} = options ?? {};

  const queryKey =  queryOptions?.queryKey ?? getGetJobQueryKey(id);



    const queryFn: QueryFunction<Awaited<ReturnType<typeof getJob>>> = ({ signal }) => getJob(id, { signal, ...requestOptions });





   return  { queryKey, queryFn, enabled: id !== null && id !== undefined, ...queryOptions} as CreateQueryOptions<Awaited<ReturnType<typeof getJob>>, TError, TData> & { queryKey: DataTag<QueryKey, TData, TError> }
}

export type GetJobQueryResult = NonNullable<Awaited<ReturnType<typeof getJob>>>
export type GetJobQueryError = ErrorType<ProblemSchema>


/**
 * @summary Get your job's status and result
 */

export function createGetJob<TData = Awaited<ReturnType<typeof getJob>>, TError = ErrorType<ProblemSchema>>(
 id: () =>  string, options?: () => { query?:Partial<CreateQueryOptions<Awaited<ReturnType<typeof getJob>>, TError, TData>>, request?: SecondParameter<typeof customFetch>}
 , queryClient?: () => QueryClient
 ): CreateQueryResult<TData, TError> & { queryKey: DataTag<QueryKey, TData, TError> } {



  const query = createQuery(() => getGetJobQueryOptions(id(),options?.()), queryClient) as CreateQueryResult<TData, TError> & { queryKey: DataTag<QueryKey, TData, TError> };

  return query
}






export type awaitJobResponse200 = {
  data: unknown
  status: 200
}

export type awaitJobResponse202 = {
  data: void
  status: 202
}

export type awaitJobResponse204 = {
  data: void
  status: 204
}

export type awaitJobResponse401 = {
  data: ProblemSchema
  status: 401
}

export type awaitJobResponse404 = {
  data: ProblemSchema
  status: 404
}

export type awaitJobResponse410 = {
  data: ProblemSchema
  status: 410
}

export type awaitJobResponse500 = {
  data: ProblemSchema
  status: 500
}

export type awaitJobResponseSuccess = (awaitJobResponse200 | awaitJobResponse202 | awaitJobResponse204) & {
  headers: Headers;
};
export type awaitJobResponseError = (awaitJobResponse401 | awaitJobResponse404 | awaitJobResponse410 | awaitJobResponse500) & {
  headers: Headers;
};

export type awaitJobResponse = (awaitJobResponseSuccess | awaitJobResponseError)

export const getAwaitJobUrl = (id: string,) => {




  return `/api/v1/jobs/${id}/await`
}

/**
 * Returns the job result directly. On 202, repeat this request after the Retry-After delay. Ending the request does not cancel the job.
 * @summary Wait up to 30 seconds for your job to finish
 */
export const awaitJob = async (id: string, options?: RequestInit): Promise<awaitJobResponse> => {

  return customFetch<awaitJobResponse>(getAwaitJobUrl(id),
  {
    ...options,
    method: 'GET'


  }
);}





export const getAwaitJobQueryKey = (id: string,) => {
    return [
    `/api/v1/jobs/${id}/await`
    ] as const;
    }


export const getAwaitJobQueryOptions = <TData = Awaited<ReturnType<typeof awaitJob>>, TError = ErrorType<ProblemSchema>>(id: string, options?: { query?:Partial<CreateQueryOptions<Awaited<ReturnType<typeof awaitJob>>, TError, TData>>, request?: SecondParameter<typeof customFetch>}
) => {

const {query: queryOptions, request: requestOptions} = options ?? {};

  const queryKey =  queryOptions?.queryKey ?? getAwaitJobQueryKey(id);



    const queryFn: QueryFunction<Awaited<ReturnType<typeof awaitJob>>> = ({ signal }) => awaitJob(id, { signal, ...requestOptions });





   return  { queryKey, queryFn, enabled: id !== null && id !== undefined, ...queryOptions} as CreateQueryOptions<Awaited<ReturnType<typeof awaitJob>>, TError, TData> & { queryKey: DataTag<QueryKey, TData, TError> }
}

export type AwaitJobQueryResult = NonNullable<Awaited<ReturnType<typeof awaitJob>>>
export type AwaitJobQueryError = ErrorType<ProblemSchema>


/**
 * @summary Wait up to 30 seconds for your job to finish
 */

export function createAwaitJob<TData = Awaited<ReturnType<typeof awaitJob>>, TError = ErrorType<ProblemSchema>>(
 id: () =>  string, options?: () => { query?:Partial<CreateQueryOptions<Awaited<ReturnType<typeof awaitJob>>, TError, TData>>, request?: SecondParameter<typeof customFetch>}
 , queryClient?: () => QueryClient
 ): CreateQueryResult<TData, TError> & { queryKey: DataTag<QueryKey, TData, TError> } {



  const query = createQuery(() => getAwaitJobQueryOptions(id(),options?.()), queryClient) as CreateQueryResult<TData, TError> & { queryKey: DataTag<QueryKey, TData, TError> };

  return query
}






