export async function sendPrompt(prompt?: string) {
  const response = await fetch("http://localhost:3000/ai", {
    method: "POST",
    headers: {
      "Content-Type": "application/json"
    },
    body: JSON.stringify({
      prompt
    })
  });

  if (!response.ok) {
    throw new Error("Request failed");
  }

  return response.json();
}