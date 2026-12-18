import { createApp } from "vue";
import App from "./App.vue";
import { strings } from "./i18n";

document.title = strings.app.name;

createApp(App).mount("#app");