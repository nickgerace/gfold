export default {
  defaultIgnores: false,
  parserPreset: {
    parserOpts: {
      headerPattern: /^([^:\s]+): (.+)$/,
      headerCorrespondence: ["type", "subject"],
    },
  },
  plugins: [
    {
      rules: {
        "no-co-authors": ({ raw }) => [
          !/^[ \t]*co-authored-by[ \t]*:/im.test(raw),
          "commit message must not contain co-authors",
        ],
      },
    },
  ],
  rules: {
    "body-empty": [2, "never"],
    "header-max-length": [2, "always", 50],
    "no-co-authors": [2, "always"],
    "subject-empty": [2, "never"],
    "type-empty": [2, "never"],
  },
};
