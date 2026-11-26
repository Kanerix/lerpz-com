export function getErrorPageContent(status: number): {
    title: string;
    description: string;
    retryable: boolean;
} {
    switch (status) {
        case 401:
            return {
                title: "Sign-in required",
                description:
                    "Sign in to open this page, or return to the home page.",
                retryable: false,
            };
        case 403:
            return {
                title: "Access denied",
                description:
                    "You do not have permission to open this page. Check your account or return to the home page.",
                retryable: false,
            };
        case 404:
            return {
                title: "Page not found",
                description:
                    "We could not find a page at this address. Check the link, or head back to a familiar place.",
                retryable: false,
            };
        case 408:
        case 504:
            return {
                title: "The request timed out",
                description:
                    "This page took too long to respond. Wait a moment, then try again.",
                retryable: true,
            };
        case 429:
            return {
                title: "Too many requests",
                description:
                    "Please wait a little before trying again. You can return to the home page in the meantime.",
                retryable: true,
            };
        case 503:
            return {
                title: "Service unavailable",
                description:
                    "This service is not available right now. Try again later, or return to the home page.",
                retryable: true,
            };
        default:
            return {
                title:
                    status >= 500
                        ? "Something went wrong"
                        : "This page could not be loaded",
                description:
                    status >= 500
                        ? "We could not load this page. Try again, or return to the home page."
                        : "The request could not be completed. Check the address, or return to the home page.",
                retryable: status >= 500,
            };
    }
}
