package pages

type composerProps struct {
	Action string `json:"action"`
	Token  string `json:"token"`
	Text   string `json:"text"`
	Error  string `json:"error"`
}

func firstOf(values ...string) string {
	for _, v := range values {
		if v != "" {
			return v
		}
	}

	return ""
}
