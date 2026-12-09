import { defineRailway, project, service } from "railway/iac";
// This repository manages only its own resources in the environment. Other
// repositories export their own partial name.
// See https://docs.railway.com/infrastructure-as-code#multi-repo-projects
export const partial = "wechat-rs";
export default defineRailway(() => {
  const wechatRs = service("wechat-rs", {
    build: { buildEnvironment: "V3", builder: "DOCKERFILE", dockerfilePath: "Dockerfile" },
    replicas: { "iad": 1 },
    domains: ["auth.linxi.chat"],
    deploy: {
      startCommand: "wechat-rs",
      healthcheckPath: "/api/monitor/status",
      healthcheckTimeout: 100,
      restartPolicyType: "ON_FAILURE",
      restartPolicyMaxRetries: 10,
    },
  });

  return project("wechat-rs", {
    variables: { managed: false },
    resources: [wechatRs],
  });
});
