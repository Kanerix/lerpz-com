const contactEmail = "kas@lerpz.com";

function mailtoWithSubject(subject: string) {
    return `mailto:${contactEmail}?subject=${encodeURIComponent(subject)}`;
}

export const site = {
    name: "Lerpz",
    description:
        "Independent software, built in the open. Explore Lerpz AI, a shared " +
        "workspace for chat, images, video and agents, or meet the developer " +
        "behind it.",
    appUrl: "https://app.lerpz.com",
    contactEmail,
    requestAccessUrl: mailtoWithSubject("Access to Lerpz AI"),
    requestSwitchOnUrl: mailtoWithSubject("Please switch on Lerpz AI"),
    portfolioUrl: "https://portfolio.lerpz.com",
    brandUrl: "https://brand.lerpz.com",
    githubUrl: "https://github.com/kanerix/lerpz-com",
} as const;
