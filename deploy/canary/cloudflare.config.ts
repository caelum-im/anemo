// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

// The Worker that serves the canary web build from site/.
// .github/workflows/canary.yml deploys it; see "Canary builds" in the README.
//
//   node prepare.js && npx cf deploy
import { bindings, defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "caelum-canary-anemo",
    entrypoint: "./worker.js",
    compatibilityDate: "2026-12-27",
    assets: { runWorkerFirst: ["/*.wasm"] },
    env: { ASSETS: bindings.assets() },
    // As a custom domain, it gets a certificate of its own: the zone's covers
    // only one level of subdomains.
    domains: ["canary.anemo.caelum.im"],
  },
});
