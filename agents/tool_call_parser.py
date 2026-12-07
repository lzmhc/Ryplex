from typing import Generator, Dict
from memory.message import TokenEvent, StopEvent, \
    AssistantMessage, TextOutput, FunctionCall, ContentEvent, ContentDeltaEvent


class ToolCallParser:
    def __init__(self):
        self.call_id = None
        self.name = None
        self.args = None
    def process_stream(self, stream: Generator):
        for event in stream:
            # print(event)
            if event.type == "response.output_text.delta":
                yield ContentDeltaEvent(event.delta)
            elif event.type == "response.output_text.done":
                yield AssistantMessage(event.text)
            elif event.type == "response.output_item.added":
                item = event.item
                if item.type == "function_call":
                    self.name = item.name
                    self.call_id = item.call_id
            elif event.type == "response.function_call_arguments.done":
                self.args = event.arguments
            elif event.type == "response.output_item.done":
                item = event.item
                if item.type == "web_search_call":
                    self.call_id = item.id
                    self.name = item.type
                    action = item.action
                    if action is not None:
                        if action.type == "open_page":
                            self.args = action.url
                        if action.type == "search":
                            self.args = action.query
                        if action.type == "find_in_page":
                            self.args = action.url
            elif event.type == "response.completed":
                item_types = []
                usage = event.response.usage
                yield TokenEvent(usage.input_tokens, usage.output_tokens, usage.total_tokens)
                output = event.response.output
                print(output)
                for item in output:
                    if getattr(item, "type", None) is not None:
                        item_types.append(item.type)
                    if getattr(item, "phase", None) is not None and item.phase == "final_answer":
                        print("stop")
                        yield StopEvent()
                if item_types.count("function_call") > 0 :
                    pass
                else:
                    print("stop")
                    yield StopEvent()
            if self.call_id is not None and self.name is not None and self.args is not None:
                yield FunctionCall(self.call_id, self.name, self.args)
                self.call_id = None
                self.name = None
                self.args = None
